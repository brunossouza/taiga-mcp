//! Tool input schemas shared by the project/user-story/task/issue tools.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Escape hatch for Taiga filters not modelled explicitly (`status__is_closed`, ...).
pub type Filters = BTreeMap<String, Value>;

/// A plain resource identifier.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct IdParams {
    /// Taiga resource id.
    pub id: i64,
}

/// Common pagination controls.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct PageParams {
    /// Page number, starting at 1.
    pub page: Option<u32>,
    /// Results per page (1-500).
    pub page_size: Option<u32>,
    /// Fetch every page up to TAIGA_MAX_PAGINATION_PAGES.
    pub all: Option<bool>,
}

// ---------------------------------------------------------------- projects

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct ProjectsListParams {
    /// Page number, starting at 1.
    pub page: Option<u32>,
    /// Results per page (1-500).
    pub page_size: Option<u32>,
    /// Fetch every page up to TAIGA_MAX_PAGINATION_PAGES.
    pub all: Option<bool>,
    /// Only projects where this user id is a member.
    pub member: Option<i64>,
    pub is_looking_for_people: Option<bool>,
    pub is_featured: Option<bool>,
    pub is_backlog_activated: Option<bool>,
    pub is_kanban_activated: Option<bool>,
    /// Ordering field, e.g. `name` or `-created_date`.
    pub order_by: Option<String>,
    /// Extra raw filters, e.g. `{"name__icontains": "demo"}`.
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProjectCreateParams {
    /// Project name.
    pub name: String,
    /// Project description.
    pub description: Option<String>,
    /// Base project template id.
    pub creation_template: Option<i64>,
    pub is_backlog_activated: Option<bool>,
    pub is_issues_activated: Option<bool>,
    pub is_kanban_activated: Option<bool>,
    pub is_wiki_activated: Option<bool>,
    pub is_private: Option<bool>,
    /// `whereby-com`, `jitsi`, `talky` or `custom`.
    pub videoconferences: Option<String>,
    pub videoconferences_extra_data: Option<String>,
    pub total_milestones: Option<f64>,
    pub total_story_points: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProjectUpdateParams {
    /// Project id.
    pub id: i64,
    /// Current project version (optimistic concurrency control).
    pub version: u32,
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_backlog_activated: Option<bool>,
    pub is_issues_activated: Option<bool>,
    pub is_kanban_activated: Option<bool>,
    pub is_wiki_activated: Option<bool>,
    pub is_private: Option<bool>,
    pub videoconferences: Option<String>,
    pub videoconferences_extra_data: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProjectSlugParams {
    /// Project slug (the URL-friendly name).
    pub slug: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProjectTagCreateParams {
    /// Project id.
    pub id: i64,
    /// Tag name.
    pub tag: String,
    /// Optional HEX color, e.g. `#AABBCC`.
    pub color: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProjectTagEditParams {
    /// Project id.
    pub id: i64,
    /// Current tag name.
    pub from_tag: String,
    /// New tag name.
    pub to_tag: Option<String>,
    /// New HEX color.
    pub color: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProjectTagDeleteParams {
    /// Project id.
    pub id: i64,
    /// Tag name.
    pub tag: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WatchParams {
    /// Resource id.
    pub id: i64,
    /// Notification level: 1 = all, 2 = involved, 3 = none.
    pub notify_level: Option<i64>,
}

// ----------------------------------------------------------- user stories

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryListParams {
    /// Project id.
    pub project: i64,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    pub owner: Option<i64>,
    pub epic: Option<i64>,
    pub milestone: Option<i64>,
    pub role: Option<i64>,
    /// Tag names.
    pub tags: Option<Vec<String>>,
    /// User id watching the story.
    pub watchers: Option<i64>,
    /// Filter by open/closed state (`status__is_closed`).
    pub is_closed: Option<bool>,
    pub exclude_status: Option<i64>,
    pub exclude_tags: Option<Vec<String>>,
    pub exclude_assigned_to: Option<i64>,
    pub exclude_epic: Option<i64>,
    /// Ordering field, e.g. `backlog_order`.
    pub order_by: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryCreateParams {
    /// Project id.
    pub project: i64,
    /// Story title.
    pub subject: String,
    pub description: Option<String>,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    pub milestone: Option<i64>,
    pub tags: Option<Vec<String>>,
    /// Story points keyed by role id (as string) to point id, e.g. `{"1": 4}`.
    pub points: Option<BTreeMap<String, i64>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub client_requirement: Option<bool>,
    pub team_requirement: Option<bool>,
    /// Tuple `[service, id]`.
    pub external_reference: Option<Vec<String>>,
    pub sprint_order: Option<i64>,
    pub backlog_order: Option<i64>,
    pub kanban_order: Option<i64>,
    pub watchers: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryUpdateParams {
    /// User story id.
    pub id: i64,
    /// Current version (optimistic concurrency control).
    pub version: u32,
    pub subject: Option<String>,
    pub description: Option<String>,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    pub milestone: Option<i64>,
    pub tags: Option<Vec<String>>,
    /// Story points keyed by role id (as string) to point id, e.g. `{"1": 4}`.
    pub points: Option<BTreeMap<String, i64>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub client_requirement: Option<bool>,
    pub team_requirement: Option<bool>,
    pub external_reference: Option<Vec<String>>,
    pub sprint_order: Option<i64>,
    pub backlog_order: Option<i64>,
    pub kanban_order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct RefParams {
    /// Project id.
    pub project: i64,
    /// Resource reference number inside the project.
    #[serde(rename = "ref")]
    #[schemars(rename = "ref")]
    pub r#ref: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryBulkCreateParams {
    /// Project id.
    pub project_id: i64,
    /// Story subjects, one per line.
    pub bulk_stories: String,
    pub status_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct BulkOrderItem {
    /// User story id.
    pub us_id: i64,
    /// New position.
    pub order: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryBulkOrderParams {
    /// Project id.
    pub project_id: i64,
    /// User story ids in the new order (Taiga `bulk_userstories`).
    pub bulk_userstories: Vec<i64>,
    /// Optional milestone (sprint) id.
    pub milestone_id: Option<i64>,
    /// Place the stories after this user story id.
    pub after_userstory_id: Option<i64>,
    /// Place the stories before this user story id.
    pub before_userstory_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryBulkSprintOrderParams {
    /// Project id.
    pub project_id: i64,
    /// Milestone (sprint) id.
    pub milestone_id: i64,
    /// User story ids in the new order (Taiga `bulk_userstories`).
    pub bulk_userstories: Vec<i64>,
    /// Place the stories after this user story id.
    pub after_userstory_id: Option<i64>,
    /// Place the stories before this user story id.
    pub before_userstory_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryBulkKanbanOrderParams {
    /// Project id.
    pub project_id: i64,
    /// Target user story status id.
    pub status_id: i64,
    /// User story ids in the new order (Taiga `bulk_userstories`).
    pub bulk_userstories: Vec<i64>,
    /// Optional swimlane id.
    pub swimlane_id: Option<i64>,
    /// Place the stories after this user story id.
    pub after_userstory_id: Option<i64>,
    /// Place the stories before this user story id.
    pub before_userstory_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct UserStoryBulkMilestoneParams {
    /// Project id.
    pub project_id: i64,
    /// Target milestone (sprint) id.
    pub milestone_id: i64,
    /// New order for each story.
    pub bulk_stories: Vec<BulkOrderItem>,
}

// -------------------------------------------------------------- attachments

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct AttachmentsListParams {
    /// Project id.
    pub project: i64,
    /// Owning object id (user story, task, issue, ...).
    pub object_id: i64,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
}

// ------------------------------------------------------------------- epics

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct EpicListParams {
    /// Project id.
    pub project: Option<i64>,
    /// Project slug (alternative to `project`).
    #[serde(rename = "project__slug")]
    #[schemars(rename = "project__slug")]
    pub project_slug: Option<String>,
    pub assigned_to: Option<i64>,
    pub status: Option<i64>,
    /// Filter by open/closed state (`status__is_closed`).
    pub is_closed: Option<bool>,
    pub order_by: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicCreateParams {
    /// Project id.
    pub project: i64,
    /// Epic title.
    pub subject: String,
    pub description: Option<String>,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    /// HEX color, e.g. `#ABCABC`.
    pub color: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub is_closed: Option<bool>,
    pub client_requirement: Option<bool>,
    pub team_requirement: Option<bool>,
    pub epics_order: Option<i64>,
    pub watchers: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicUpdateParams {
    /// Epic id.
    pub id: i64,
    /// Current version (optimistic concurrency control).
    pub version: u32,
    pub subject: Option<String>,
    pub description: Option<String>,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    pub color: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub is_closed: Option<bool>,
    pub client_requirement: Option<bool>,
    pub team_requirement: Option<bool>,
    pub epics_order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicBulkCreateParams {
    /// Project id.
    pub project_id: i64,
    /// Epic subjects, one per line.
    pub bulk_epics: String,
    pub status_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicIdParams {
    /// Epic id.
    pub epic_id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicRelateParams {
    /// Epic id.
    pub epic_id: i64,
    /// User story id.
    pub user_story: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicUnrelateParams {
    /// Epic id.
    pub epic_id: i64,
    /// User story id.
    pub userstory_id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EpicRelatedBulkParams {
    /// Epic id.
    pub epic_id: i64,
    /// Project id.
    pub project_id: i64,
    /// User story subjects, one per line.
    pub bulk_userstories: String,
}

// ------------------------------------------------------------- wiki pages

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct WikiListParams {
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WikiCreateParams {
    /// Project id.
    pub project: i64,
    /// Page slug (also used in URLs).
    pub slug: String,
    /// Page content (markdown).
    pub content: String,
    pub watchers: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WikiUpdateParams {
    /// Wiki page id.
    pub id: i64,
    /// Current version (optimistic concurrency control).
    pub version: u32,
    pub content: Option<String>,
    pub slug: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WikiSlugParams {
    /// Page slug.
    pub slug: String,
    /// Project id.
    pub project: i64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct WikiLinkListParams {
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WikiLinkCreateParams {
    /// Project id.
    pub project: i64,
    /// Link title.
    pub title: String,
    /// Slug of the target wiki page.
    pub href: String,
    pub order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WikiLinkUpdateParams {
    /// Wiki link id.
    pub id: i64,
    pub title: Option<String>,
    pub href: Option<String>,
    pub order: Option<i64>,
}

// ------------------------------------------------------------- memberships

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct MembershipListParams {
    /// Project id.
    pub project: Option<i64>,
    /// Role id.
    pub role: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct MembershipCreateParams {
    /// Project id.
    pub project: i64,
    /// Role id.
    pub role: i64,
    /// Username or email to invite.
    pub username: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct MembershipUpdateParams {
    /// Membership id.
    pub id: i64,
    /// New role id.
    pub role: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct BulkMembershipItem {
    /// Role id.
    pub role_id: i64,
    /// Username or email.
    pub username: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct MembershipBulkCreateParams {
    /// Project id.
    pub project_id: i64,
    /// Invitations to send.
    pub bulk_memberships: Vec<BulkMembershipItem>,
}

// ------------------------------------------------------------------- roles

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct RoleListParams {
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct RoleCreateParams {
    /// Project id.
    pub project: i64,
    /// Role name.
    pub name: String,
    /// Permission codenames.
    pub permissions: Option<Vec<String>>,
    pub order: Option<i64>,
    /// Whether the role computes story points.
    pub computable: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct RoleUpdateParams {
    /// Role id.
    pub id: i64,
    pub name: Option<String>,
    pub permissions: Option<Vec<String>>,
    pub order: Option<i64>,
    pub computable: Option<bool>,
}

// ------------------------------------------------------------------- users

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct UserListParams {
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

// -------------------------------------------------------------- taxonomies

/// Status-like configuration lists (statuses, types, priorities, severities, points).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TaxonomyResource {
    /// User story statuses (`/userstory-statuses`).
    UserStoryStatus,
    /// Task statuses (`/task-statuses`).
    TaskStatus,
    /// Issue statuses (`/issue-statuses`).
    IssueStatus,
    /// Epic statuses (`/epic-statuses`).
    EpicStatus,
    /// Issue types (`/issue-types`).
    IssueType,
    /// Issue priorities (`/priorities`).
    Priority,
    /// Issue severities (`/severities`).
    Severity,
    /// Story point values (`/points`), which also require `value`.
    Points,
}

impl TaxonomyResource {
    pub fn endpoint(self) -> &'static str {
        match self {
            Self::UserStoryStatus => "/userstory-statuses",
            Self::TaskStatus => "/task-statuses",
            Self::IssueStatus => "/issue-statuses",
            Self::EpicStatus => "/epic-statuses",
            Self::IssueType => "/issue-types",
            Self::Priority => "/priorities",
            Self::Severity => "/severities",
            Self::Points => "/points",
        }
    }

    pub fn bulk_field(self) -> &'static str {
        match self {
            Self::UserStoryStatus => "bulk_userstory_statuses",
            Self::TaskStatus => "bulk_task_statuses",
            Self::IssueStatus => "bulk_issue_statuses",
            Self::EpicStatus => "bulk_epic_statuses",
            Self::IssueType => "bulk_issue_types",
            Self::Priority => "bulk_priorities",
            Self::Severity => "bulk_severities",
            Self::Points => "bulk_points",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaxonomyListParams {
    /// Which taxonomy to read.
    pub resource: TaxonomyResource,
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaxonomyCreateParams {
    /// Which taxonomy to write.
    pub resource: TaxonomyResource,
    /// Project id.
    pub project: i64,
    /// Display name.
    pub name: String,
    /// HEX color, e.g. `#AABBCC`.
    pub color: Option<String>,
    pub order: Option<i64>,
    pub is_closed: Option<bool>,
    /// Numeric value (only for the `points` resource).
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaxonomyUpdateParams {
    /// Which taxonomy to update.
    pub resource: TaxonomyResource,
    /// Item id.
    pub id: i64,
    pub name: Option<String>,
    pub color: Option<String>,
    pub order: Option<i64>,
    pub is_closed: Option<bool>,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaxonomyByIdParams {
    /// Which taxonomy to access.
    pub resource: TaxonomyResource,
    /// Item id.
    pub id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaxonomyDeleteParams {
    /// Which taxonomy to delete from.
    pub resource: TaxonomyResource,
    /// Item id.
    pub id: i64,
    /// Replacement item id, sent as Taiga's required `moveTo` query parameter.
    pub move_to: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaxonomyBulkOrderParams {
    /// Which taxonomy to reorder.
    pub resource: TaxonomyResource,
    /// Project id.
    pub project: i64,
    /// List of `[id, order]` pairs.
    pub bulk_orders: Vec<[i64; 2]>,
}

// ------------------------------------------------------- custom attributes

/// Entities that support custom attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CustomAttributeEntity {
    Epic,
    Userstory,
    Task,
    Issue,
}

impl CustomAttributeEntity {
    pub fn definitions(self) -> &'static str {
        match self {
            Self::Epic => "/epic-custom-attributes",
            Self::Userstory => "/userstory-custom-attributes",
            Self::Task => "/task-custom-attributes",
            Self::Issue => "/issue-custom-attributes",
        }
    }

    pub fn values(self) -> &'static str {
        match self {
            Self::Epic => "/epics/custom-attributes-values",
            Self::Userstory => "/userstories/custom-attributes-values",
            Self::Task => "/tasks/custom-attributes-values",
            Self::Issue => "/issues/custom-attributes-values",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct CustomAttributeListParams {
    /// Entity whose attributes are listed.
    pub entity: CustomAttributeEntity,
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct CustomAttributeCreateParams {
    /// Entity that owns the attribute.
    pub entity: CustomAttributeEntity,
    /// Project id.
    pub project: i64,
    /// Attribute name.
    pub name: String,
    pub description: Option<String>,
    pub order: Option<i64>,
    /// `text`, `multiline`, `richtext`, `date`, `url`, `dropdown`, `checkbox` or `number`.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub attribute_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct CustomAttributeUpdateParams {
    /// Entity that owns the attribute.
    pub entity: CustomAttributeEntity,
    /// Attribute id.
    pub id: i64,
    pub name: Option<String>,
    pub description: Option<String>,
    pub order: Option<i64>,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub attribute_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct CustomAttributeByIdParams {
    /// Entity that owns the attribute.
    pub entity: CustomAttributeEntity,
    /// Attribute definition id.
    pub id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct CustomAttributeValuesParams {
    /// Entity instance whose values are read/written.
    pub entity: CustomAttributeEntity,
    /// Entity instance id (epic, user story, task or issue id).
    pub id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct CustomAttributeValuesUpdateParams {
    /// Entity instance whose values are written.
    pub entity: CustomAttributeEntity,
    /// Entity instance id.
    pub id: i64,
    /// Current object version (optimistic concurrency control).
    pub version: u32,
    /// Map of attribute id (as string) to value.
    pub attributes_values: BTreeMap<String, Value>,
    /// Optional description field kept by Taiga alongside the values.
    pub description: Option<String>,
}

// ---------------------------------------------------------------- resolver

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ResolverProjectParams {
    /// Project slug (not the numeric project id).
    pub project: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ResolverProjectRefParams {
    /// Project slug (not the numeric project id).
    pub project: String,
    /// Reference number inside the project for the entity type handled by this resolver.
    pub r#ref: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ResolverProjectSlugParams {
    /// Project slug (not the numeric project id).
    pub project: String,
    /// Slug of the milestone or wiki page.
    pub slug: String,
}

// ------------------------------------------------------------ search/timeline

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct SearchParams {
    /// Project id (numeric).
    pub project: i64,
    /// Search term; this parameter is named `text`.
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TimelineParams {
    /// User or project id, depending on the timeline kind.
    pub id: i64,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
}

// ----------------------------------------------------------------- history

/// Entities that expose change history and comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HistoryEntity {
    Userstory,
    Task,
    Issue,
    Wiki,
}

impl HistoryEntity {
    pub fn path(self) -> &'static str {
        match self {
            Self::Userstory => "userstory",
            Self::Task => "task",
            Self::Issue => "issue",
            Self::Wiki => "wiki",
        }
    }

    /// Endpoint used to PATCH the entity when adding a comment.
    pub fn collection(self) -> &'static str {
        match self {
            Self::Userstory => "/userstories",
            Self::Task => "/tasks",
            Self::Issue => "/issues",
            Self::Wiki => "/wiki",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct HistoryParams {
    /// Entity whose history is read.
    pub entity: HistoryEntity,
    /// Entity id.
    pub id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct HistoryCommentParams {
    /// Entity that owns the comment.
    pub entity: HistoryEntity,
    /// Entity id.
    pub id: i64,
    /// Comment id (from the history entry).
    pub comment_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct HistoryCommentEditParams {
    /// Entity that owns the comment.
    pub entity: HistoryEntity,
    /// Entity id.
    pub id: i64,
    /// Comment id (from the history entry).
    pub comment_id: String,
    /// New comment text.
    pub comment: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct HistoryCommentCreateParams {
    /// Entity receiving the comment.
    pub entity: HistoryEntity,
    /// Entity id.
    pub id: i64,
    /// Comment text.
    pub comment: String,
    /// Current entity version (optimistic concurrency control).
    pub version: u32,
}

// ---------------------------------------------------------------- webhooks

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct WebhookListParams {
    /// Project id.
    pub project: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WebhookCreateParams {
    /// Project id.
    pub project: i64,
    /// Webhook name.
    pub name: String,
    /// Destination URL.
    pub url: String,
    /// Shared secret key.
    pub key: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct WebhookUpdateParams {
    /// Webhook id.
    pub id: i64,
    pub name: Option<String>,
    pub url: Option<String>,
    pub key: Option<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct WebhookLogListParams {
    /// Webhook id.
    pub webhook: Option<i64>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

// ----------------------------------------------------------- export/import

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ExportParams {
    /// Project id to export.
    pub id: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ImportParams {
    /// Project dump, as returned by `project_export`.
    pub dump: Value,
}

// -------------------------------------------------------------- milestones

#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
pub struct MilestoneListParams {
    /// Project id.
    pub project: Option<i64>,
    /// `true` for closed milestones, `false` for open ones.
    pub closed: Option<bool>,
    pub order_by: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct MilestoneCreateParams {
    /// Project id.
    pub project: i64,
    /// Sprint name.
    pub name: String,
    /// Start date (YYYY-MM-DD).
    pub estimated_start: String,
    /// End date (YYYY-MM-DD).
    pub estimated_finish: String,
    /// Available story points.
    pub disponibility: Option<f64>,
    pub slug: Option<String>,
    pub order: Option<i64>,
    pub watchers: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct MilestoneUpdateParams {
    /// Milestone id.
    pub id: i64,
    pub name: Option<String>,
    /// Start date (YYYY-MM-DD).
    pub estimated_start: Option<String>,
    /// End date (YYYY-MM-DD).
    pub estimated_finish: Option<String>,
    pub disponibility: Option<f64>,
    pub slug: Option<String>,
    pub order: Option<i64>,
    pub closed: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct AttachmentCreateParams {
    /// Project id.
    pub project: i64,
    /// Owning object id (user story, task or issue id).
    pub object_id: i64,
    /// Path to a file inside TAIGA_ALLOWED_UPLOAD_DIRS.
    pub file_path: Option<String>,
    /// Base64-encoded content (alternative to `file_path`).
    pub content_base64: Option<String>,
    /// File name sent to Taiga; inferred from `file_path` when omitted.
    pub filename: Option<String>,
    /// Optional attachment description.
    pub description: Option<String>,
    /// Mark the attachment as deprecated.
    pub is_deprecated: Option<bool>,
    /// Whether the upload originated from a comment.
    pub from_comment: Option<bool>,
    /// MIME type; inferred from the file extension when omitted.
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct AttachmentUpdateParams {
    /// Attachment id.
    pub id: i64,
    /// New description.
    pub description: Option<String>,
    /// Mark the attachment as deprecated.
    pub is_deprecated: Option<bool>,
}

// ------------------------------------------------------------------- tasks

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaskListParams {
    /// Project id.
    pub project: i64,
    pub status: Option<i64>,
    pub user_story: Option<i64>,
    pub assigned_to: Option<i64>,
    pub owner: Option<i64>,
    pub milestone: Option<i64>,
    pub role: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub watchers: Option<i64>,
    /// Filter by open/closed state (`status__is_closed`).
    pub is_closed: Option<bool>,
    pub exclude_status: Option<i64>,
    pub exclude_tags: Option<Vec<String>>,
    pub exclude_assigned_to: Option<i64>,
    pub exclude_owner: Option<i64>,
    pub order_by: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaskCreateParams {
    /// Project id.
    pub project: i64,
    /// Task title.
    pub subject: String,
    pub description: Option<String>,
    pub user_story: Option<i64>,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    pub milestone: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub is_iocaine: Option<bool>,
    /// Tuple `[service, id]`.
    pub external_reference: Option<Vec<String>>,
    pub us_order: Option<i64>,
    pub taskboard_order: Option<i64>,
    pub watchers: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaskUpdateParams {
    /// Task id.
    pub id: i64,
    /// Current version (optimistic concurrency control).
    pub version: u32,
    pub subject: Option<String>,
    pub description: Option<String>,
    pub user_story: Option<i64>,
    pub status: Option<i64>,
    pub assigned_to: Option<i64>,
    pub milestone: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub is_iocaine: Option<bool>,
    pub external_reference: Option<Vec<String>>,
    pub us_order: Option<i64>,
    pub taskboard_order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct TaskBulkCreateParams {
    /// Project id.
    pub project_id: i64,
    /// Task subjects, one per line.
    pub bulk_tasks: String,
    pub status_id: Option<i64>,
    /// Milestone (sprint) id. Taiga currently requires it on bulk creation.
    pub milestone_id: Option<i64>,
    /// User story id. Sent to Taiga as `us_id`; the story must belong to the same milestone.
    pub user_story_id: Option<i64>,
}

// ------------------------------------------------------------------ issues

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct IssueListParams {
    /// Project id.
    pub project: i64,
    pub status: Option<i64>,
    pub severity: Option<i64>,
    pub priority: Option<i64>,
    /// Issue type id.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub issue_type: Option<i64>,
    pub assigned_to: Option<i64>,
    pub owner: Option<i64>,
    pub milestone: Option<i64>,
    pub role: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub watchers: Option<i64>,
    /// Filter by open/closed state (`status__is_closed`).
    pub is_closed: Option<bool>,
    pub exclude_status: Option<i64>,
    pub exclude_severity: Option<i64>,
    pub exclude_priority: Option<i64>,
    pub exclude_assigned_to: Option<i64>,
    pub order_by: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub all: Option<bool>,
    pub filters: Option<Filters>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct IssueCreateParams {
    /// Project id.
    pub project: i64,
    /// Issue title.
    pub subject: String,
    pub description: Option<String>,
    pub status: Option<i64>,
    /// Issue type id.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub issue_type: Option<i64>,
    pub severity: Option<i64>,
    pub priority: Option<i64>,
    pub assigned_to: Option<i64>,
    pub milestone: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub is_closed: Option<bool>,
    pub watchers: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct IssueUpdateParams {
    /// Issue id.
    pub id: i64,
    /// Current version (optimistic concurrency control).
    pub version: u32,
    pub subject: Option<String>,
    pub description: Option<String>,
    pub status: Option<i64>,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub issue_type: Option<i64>,
    pub severity: Option<i64>,
    pub priority: Option<i64>,
    pub assigned_to: Option<i64>,
    pub milestone: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub is_blocked: Option<bool>,
    pub blocked_note: Option<String>,
    pub is_closed: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct IssueBulkCreateParams {
    /// Project id.
    pub project_id: i64,
    /// Issue subjects, one per line.
    pub bulk_issues: String,
    pub status_id: Option<i64>,
    pub priority_id: Option<i64>,
    pub severity_id: Option<i64>,
    pub type_id: Option<i64>,
}
