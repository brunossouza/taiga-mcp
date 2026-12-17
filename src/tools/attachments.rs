//! Attachment upload, edit and delete for user stories, tasks and issues.

use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use reqwest::multipart::{Form, Part};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use tokio::io::AsyncReadExt;

use crate::error::TaigaError;
use crate::mcp::params::{AttachmentCreateParams, AttachmentUpdateParams, IdParams};
use crate::mcp::{TaigaServer, response};
use crate::tools::{object, opt_value};

/// Taiga domains that support attachments.
#[derive(Debug, Clone, Copy)]
pub enum Domain {
    UserStory,
    Task,
    Issue,
    Epic,
    Wiki,
}

impl Domain {
    fn endpoint(self) -> &'static str {
        match self {
            Self::UserStory => "/userstories/attachments",
            Self::Task => "/tasks/attachments",
            Self::Issue => "/issues/attachments",
            Self::Epic => "/epics/attachments",
            Self::Wiki => "/wiki/attachments",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::UserStory => "User story attachment",
            Self::Task => "Task attachment",
            Self::Issue => "Issue attachment",
            Self::Epic => "Epic attachment",
            Self::Wiki => "Wiki attachment",
        }
    }
}

struct Upload {
    bytes: Vec<u8>,
    filename: String,
    content_type: String,
}

async fn create(
    server: &TaigaServer,
    domain: Domain,
    params: AttachmentCreateParams,
) -> CallToolResult {
    if let Err(error) = server.policy().ensure_write() {
        return response::error(&error);
    }

    let upload = match load_upload(server, &params).await {
        Ok(upload) => upload,
        Err(error) => return response::error(&error),
    };

    let part = match Part::bytes(upload.bytes)
        .file_name(upload.filename)
        .mime_str(&upload.content_type)
    {
        Ok(part) => part,
        Err(error) => {
            return response::error(&TaigaError::Upload(format!(
                "invalid MIME type '{}': {error}",
                upload.content_type
            )));
        }
    };

    let mut form = Form::new()
        .part("attached_file", part)
        .text("object_id", params.object_id.to_string())
        .text("project", params.project.to_string());
    if let Some(description) = &params.description {
        form = form.text("description", description.clone());
    }
    if let Some(is_deprecated) = params.is_deprecated {
        form = form.text("is_deprecated", is_deprecated.to_string());
    }
    if let Some(from_comment) = params.from_comment {
        form = form.text("from_comment", from_comment.to_string());
    }

    response::finish(
        server
            .client()
            .post_multipart(domain.endpoint(), form)
            .await,
    )
}

async fn update(
    server: &TaigaServer,
    domain: Domain,
    params: AttachmentUpdateParams,
) -> CallToolResult {
    if let Err(error) = server.policy().ensure_write() {
        return response::error(&error);
    }
    let payload = object(vec![
        ("description", opt_value(&params.description)),
        ("is_deprecated", opt_value(&params.is_deprecated)),
    ]);
    response::finish(
        server
            .client()
            .patch(&format!("{}/{}", domain.endpoint(), params.id), &payload)
            .await,
    )
}

async fn delete(server: &TaigaServer, domain: Domain, params: IdParams) -> CallToolResult {
    if let Err(error) = server.policy().ensure_destructive() {
        return response::error(&error);
    }
    response::finish_delete(
        server
            .client()
            .delete(&format!("{}/{}", domain.endpoint(), params.id))
            .await,
        domain.label(),
    )
}

async fn load_upload(
    server: &TaigaServer,
    params: &AttachmentCreateParams,
) -> Result<Upload, TaigaError> {
    let config = server.config();
    match (&params.file_path, &params.content_base64) {
        (Some(_), Some(_)) => Err(TaigaError::Upload(
            "provide only one of `file_path` or `content_base64`".into(),
        )),
        (None, None) => Err(TaigaError::Upload(
            "provide `file_path` or `content_base64`".into(),
        )),
        (Some(path), None) => {
            if config.allowed_upload_dirs.is_empty() {
                return Err(TaigaError::Upload(
                    "file uploads are disabled: set TAIGA_ALLOWED_UPLOAD_DIRS or use content_base64"
                        .into(),
                ));
            }
            let canonical = tokio::fs::canonicalize(path)
                .await
                .map_err(|error| TaigaError::Upload(format!("cannot read '{path}': {error}")))?;
            let allowed = config
                .allowed_upload_dirs
                .iter()
                .any(|dir| is_inside(&canonical, dir));
            if !allowed {
                return Err(TaigaError::Upload(format!(
                    "'{}' is outside TAIGA_ALLOWED_UPLOAD_DIRS",
                    canonical.display()
                )));
            }
            // Open once and validate/read the opened descriptor so a path swap
            // between the checks and the read cannot redirect or resize it.
            let file = open_allowed_file(&canonical).await?;
            let metadata = file
                .metadata()
                .await
                .map_err(|error| TaigaError::Upload(format!("cannot stat file: {error}")))?;
            if !metadata.is_file() {
                return Err(TaigaError::Upload(format!(
                    "'{}' is not a regular file",
                    canonical.display()
                )));
            }
            if metadata.len() > config.max_upload_bytes {
                return Err(TaigaError::TooLarge(format!(
                    "file has {} bytes (limit {})",
                    metadata.len(),
                    config.max_upload_bytes
                )));
            }
            let mut bytes = Vec::new();
            file.take(config.max_upload_bytes.saturating_add(1))
                .read_to_end(&mut bytes)
                .await
                .map_err(|error| TaigaError::Upload(format!("cannot read file: {error}")))?;
            if bytes.len() as u64 > config.max_upload_bytes {
                return Err(TaigaError::TooLarge(format!(
                    "file grew to {} bytes (limit {})",
                    bytes.len(),
                    config.max_upload_bytes
                )));
            }
            let filename = params
                .filename
                .clone()
                .or_else(|| {
                    canonical
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                })
                .ok_or_else(|| TaigaError::Upload("could not determine the file name".into()))?;
            let content_type = params
                .content_type
                .clone()
                .unwrap_or_else(|| guess_mime(&filename));
            Ok(Upload {
                bytes,
                filename,
                content_type,
            })
        }
        (None, Some(encoded)) => {
            let (detected_type, payload) = split_data_uri(encoded);
            let approx_bytes = payload.len() as u64 * 3 / 4;
            if approx_bytes > config.max_upload_bytes {
                return Err(TaigaError::TooLarge(format!(
                    "encoded content has about {approx_bytes} bytes (limit {})",
                    config.max_upload_bytes
                )));
            }
            let bytes = STANDARD.decode(payload.as_bytes()).map_err(|error| {
                TaigaError::Upload(format!("content_base64 is not valid base64: {error}"))
            })?;
            if bytes.len() as u64 > config.max_upload_bytes {
                return Err(TaigaError::TooLarge(format!(
                    "decoded content has {} bytes (limit {})",
                    bytes.len(),
                    config.max_upload_bytes
                )));
            }
            let filename = params.filename.clone().ok_or_else(|| {
                TaigaError::Upload("`filename` is required for base64 uploads".into())
            })?;
            let content_type = params
                .content_type
                .clone()
                .or(detected_type)
                .unwrap_or_else(|| guess_mime(&filename));
            Ok(Upload {
                bytes,
                filename,
                content_type,
            })
        }
    }
}

fn is_inside(path: &Path, dir: &Path) -> bool {
    let allowed = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    path != allowed.as_path() && path.starts_with(&allowed)
}

/// Opens a canonicalized upload path, refusing symlinks and blocking special files.
async fn open_allowed_file(canonical: &Path) -> Result<tokio::fs::File, TaigaError> {
    let mut options = tokio::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        // O_NOFOLLOW rejects a symlink swapped in after `canonicalize`; O_NONBLOCK
        // keeps a FIFO from hanging the open before it can be rejected.
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    options.open(canonical).await.map_err(|error| {
        TaigaError::Upload(format!("cannot read '{}': {error}", canonical.display()))
    })
}

/// Strips an optional `data:<mime>;base64,` prefix.
fn split_data_uri(encoded: &str) -> (Option<String>, String) {
    let trimmed = encoded.trim();
    if let Some(rest) = trimmed.strip_prefix("data:")
        && let Some((meta, payload)) = rest.split_once(',')
    {
        let mime = meta
            .split(';')
            .next()
            .filter(|mime| !mime.is_empty())
            .map(ToString::to_string);
        return (mime, payload.trim().to_string());
    }
    (None, trimmed.to_string())
}

fn guess_mime(filename: &str) -> String {
    let extension = Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mime = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "log" => "text/plain",
        "md" => "text/markdown",
        "csv" => "text/csv",
        "json" => "application/json",
        "zip" => "application/zip",
        "gz" | "tgz" => "application/gzip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        _ => "application/octet-stream",
    };
    mime.to_string()
}

#[tool_router(router = attachments_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "userstories_attachment_create",
        description = "Upload an attachment to a user story (file_path or content_base64).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_attachment_create(
        &self,
        Parameters(params): Parameters<AttachmentCreateParams>,
    ) -> CallToolResult {
        create(self, Domain::UserStory, params).await
    }

    #[tool(
        name = "userstories_attachment_update",
        description = "Update a user story attachment description or deprecation flag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_attachment_update(
        &self,
        Parameters(params): Parameters<AttachmentUpdateParams>,
    ) -> CallToolResult {
        update(self, Domain::UserStory, params).await
    }

    #[tool(
        name = "userstories_attachment_delete",
        description = "Delete a user story attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_attachment_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        delete(self, Domain::UserStory, params).await
    }

    #[tool(
        name = "tasks_attachment_create",
        description = "Upload an attachment to a task (file_path or content_base64).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_attachment_create(
        &self,
        Parameters(params): Parameters<AttachmentCreateParams>,
    ) -> CallToolResult {
        create(self, Domain::Task, params).await
    }

    #[tool(
        name = "tasks_attachment_update",
        description = "Update a task attachment description or deprecation flag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_attachment_update(
        &self,
        Parameters(params): Parameters<AttachmentUpdateParams>,
    ) -> CallToolResult {
        update(self, Domain::Task, params).await
    }

    #[tool(
        name = "tasks_attachment_delete",
        description = "Delete a task attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_attachment_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        delete(self, Domain::Task, params).await
    }

    #[tool(
        name = "issues_attachment_create",
        description = "Upload an attachment to an issue (file_path or content_base64).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_attachment_create(
        &self,
        Parameters(params): Parameters<AttachmentCreateParams>,
    ) -> CallToolResult {
        create(self, Domain::Issue, params).await
    }

    #[tool(
        name = "issues_attachment_update",
        description = "Update an issue attachment description or deprecation flag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_attachment_update(
        &self,
        Parameters(params): Parameters<AttachmentUpdateParams>,
    ) -> CallToolResult {
        update(self, Domain::Issue, params).await
    }

    #[tool(
        name = "issues_attachment_delete",
        description = "Delete an issue attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_attachment_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        delete(self, Domain::Issue, params).await
    }

    #[tool(
        name = "epics_attachment_create",
        description = "Upload an attachment to an epic (file_path or content_base64).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_attachment_create(
        &self,
        Parameters(params): Parameters<AttachmentCreateParams>,
    ) -> CallToolResult {
        create(self, Domain::Epic, params).await
    }

    #[tool(
        name = "epics_attachment_update",
        description = "Update an epic attachment description or deprecation flag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_attachment_update(
        &self,
        Parameters(params): Parameters<AttachmentUpdateParams>,
    ) -> CallToolResult {
        update(self, Domain::Epic, params).await
    }

    #[tool(
        name = "epics_attachment_delete",
        description = "Delete an epic attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_attachment_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        delete(self, Domain::Epic, params).await
    }

    #[tool(
        name = "wiki_attachment_create",
        description = "Upload an attachment to a wiki page (file_path or content_base64).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn wiki_attachment_create(
        &self,
        Parameters(params): Parameters<AttachmentCreateParams>,
    ) -> CallToolResult {
        create(self, Domain::Wiki, params).await
    }

    #[tool(
        name = "wiki_attachment_update",
        description = "Update a wiki attachment description or deprecation flag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn wiki_attachment_update(
        &self,
        Parameters(params): Parameters<AttachmentUpdateParams>,
    ) -> CallToolResult {
        update(self, Domain::Wiki, params).await
    }

    #[tool(
        name = "wiki_attachment_delete",
        description = "Delete a wiki attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn wiki_attachment_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        delete(self, Domain::Wiki, params).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guesses_common_mime_types() {
        assert_eq!(guess_mime("shot.PNG"), "image/png");
        assert_eq!(guess_mime("doc.pdf"), "application/pdf");
        assert_eq!(guess_mime("file.unknown"), "application/octet-stream");
    }

    #[test]
    fn splits_data_uri_prefix() {
        let (mime, payload) = split_data_uri("data:image/png;base64,AAAA");
        assert_eq!(mime.as_deref(), Some("image/png"));
        assert_eq!(payload, "AAAA");
    }

    #[test]
    fn keeps_plain_base64() {
        let (mime, payload) = split_data_uri(" AAAA ");
        assert!(mime.is_none());
        assert_eq!(payload, "AAAA");
    }
}
