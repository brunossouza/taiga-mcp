# Referência de tools

189 tools. Gerado a partir do catálogo em tempo de execução — não edite à mão.

Regenere com `UPDATE_DOCS=1 cargo test --test docs` após mudar nomes, descrições ou parâmetros.

> A partir da 1.0.0 estes nomes e schemas são o contrato público. Veja [STABILITY.md](STABILITY.md).

## custom

### `taiga_custom_attributes_create`

Create a custom attribute definition for an entity.

Parâmetros obrigatórios: entity, project, name

### `taiga_custom_attributes_delete`

Delete a custom attribute definition. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: entity, id

### `taiga_custom_attributes_get`

Get a custom attribute definition by id.

Parâmetros obrigatórios: entity, id

### `taiga_custom_attributes_list`

List custom attribute definitions for epic, userstory, task or issue.

Parâmetros obrigatórios: entity

### `taiga_custom_attributes_update`

Partially update a custom attribute definition.

Parâmetros obrigatórios: entity, id

### `taiga_custom_attributes_values_get`

Get the custom attribute values of a specific epic, user story, task or issue.

Parâmetros obrigatórios: entity, id

### `taiga_custom_attributes_values_update`

Update custom attribute values. `version` must be current.

Parâmetros obrigatórios: entity, id, version, attributes_values

## epics

### `taiga_epics_attachment_create`

Upload an attachment to an epic (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `taiga_epics_attachment_delete`

Delete an epic attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_epics_attachment_get`

Get an epic attachment by id.

Parâmetros obrigatórios: id

### `taiga_epics_attachment_update`

Update an epic attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `taiga_epics_attachments_list`

List attachments of an epic.

Parâmetros obrigatórios: project, object_id

### `taiga_epics_bulk_create`

Create several epics from a newline-separated subject list.

Parâmetros obrigatórios: project_id, bulk_epics

### `taiga_epics_create`

Create an epic in a project.

Parâmetros obrigatórios: project, subject

### `taiga_epics_delete`

Delete an epic. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_epics_downvote`

Remove your vote from an epic.

Parâmetros obrigatórios: id

### `taiga_epics_filters_data`

Get the filter options available for epics of a project.

Parâmetros obrigatórios: id

### `taiga_epics_get`

Get an epic by id.

Parâmetros obrigatórios: id

### `taiga_epics_get_by_ref`

Get an epic by project id and reference number. Prefer this over `taiga_resolver_epic` plus `taiga_epics_get`.

Parâmetros obrigatórios: project, ref

### `taiga_epics_list`

List epics by project (id or slug) with filters and pagination.

Parâmetros obrigatórios: —

### `taiga_epics_related_userstories_add`

Relate an existing user story to an epic.

Parâmetros obrigatórios: epic_id, user_story

### `taiga_epics_related_userstories_bulk_create`

Create user stories from a newline-separated list and relate them to an epic.

Parâmetros obrigatórios: epic_id, project_id, bulk_userstories

### `taiga_epics_related_userstories_list`

List the user stories related to an epic.

Parâmetros obrigatórios: epic_id

### `taiga_epics_related_userstories_remove`

Unlink a user story from an epic (reversible).

Parâmetros obrigatórios: epic_id, userstory_id

### `taiga_epics_unwatch`

Stop watching an epic.

Parâmetros obrigatórios: id

### `taiga_epics_update`

Partially update an epic. `version` must be current.

Parâmetros obrigatórios: id, version

### `taiga_epics_upvote`

Vote an epic.

Parâmetros obrigatórios: id

### `taiga_epics_voters`

List epic voters.

Parâmetros obrigatórios: id

### `taiga_epics_watch`

Watch an epic. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_epics_watchers`

List epic watchers.

Parâmetros obrigatórios: id

## history

### `taiga_history_comment_create`

Add a comment to an entity (posted through a PATCH with the current version).

Parâmetros obrigatórios: entity, id, comment, version

### `taiga_history_comment_delete`

Delete a history comment (reversible with undelete).

Parâmetros obrigatórios: entity, id, comment_id

### `taiga_history_comment_edit`

Edit a history comment.

Parâmetros obrigatórios: entity, id, comment_id, comment

### `taiga_history_comment_undelete`

Restore a deleted comment.

Parâmetros obrigatórios: entity, id, comment_id

### `taiga_history_comment_versions`

List the versions of a history comment.

Parâmetros obrigatórios: entity, id, comment_id

### `taiga_history_get`

Get the change history of a user story, task, issue or wiki page.

Parâmetros obrigatórios: entity, id

## issues

### `taiga_issues_attachment_create`

Upload an attachment to an issue (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `taiga_issues_attachment_delete`

Delete an issue attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_issues_attachment_get`

Get an issue attachment by id.

Parâmetros obrigatórios: id

### `taiga_issues_attachment_update`

Update an issue attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `taiga_issues_attachments_list`

List attachments of an issue.

Parâmetros obrigatórios: project, object_id

### `taiga_issues_bulk_create`

Create several issues from a newline-separated subject list.

Parâmetros obrigatórios: project_id, bulk_issues

### `taiga_issues_create`

Create an issue in a project.

Parâmetros obrigatórios: project, subject

### `taiga_issues_delete`

Delete an issue. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_issues_downvote`

Remove your vote from an issue.

Parâmetros obrigatórios: id

### `taiga_issues_filters_data`

Get the filter options available for issues of a project.

Parâmetros obrigatórios: id

### `taiga_issues_get`

Get an issue by id.

Parâmetros obrigatórios: id

### `taiga_issues_get_by_ref`

Get an issue by project id and reference number. Prefer this over `taiga_resolver_issue` plus `taiga_issues_get`.

Parâmetros obrigatórios: project, ref

### `taiga_issues_list`

List issues of a project with filters and pagination.

Parâmetros obrigatórios: project

### `taiga_issues_unwatch`

Stop watching an issue.

Parâmetros obrigatórios: id

### `taiga_issues_update`

Partially update an issue. `version` must be current.

Parâmetros obrigatórios: id, version

### `taiga_issues_upvote`

Vote an issue.

Parâmetros obrigatórios: id

### `taiga_issues_voters`

List issue voters.

Parâmetros obrigatórios: id

### `taiga_issues_watch`

Watch an issue. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_issues_watchers`

List issue watchers.

Parâmetros obrigatórios: id

## memberships

### `taiga_memberships_bulk_create`

Invite several users to a project at once.

Parâmetros obrigatórios: project_id, bulk_memberships

### `taiga_memberships_create`

Invite a user (username or email) to a project with a role.

Parâmetros obrigatórios: project, role, username

### `taiga_memberships_delete`

Remove a member from a project (reversible by inviting again).

Parâmetros obrigatórios: id

### `taiga_memberships_get`

Get a membership by id.

Parâmetros obrigatórios: id

### `taiga_memberships_list`

List project memberships, optionally filtered by project or role.

Parâmetros obrigatórios: —

### `taiga_memberships_update`

Change the role of a member.

Parâmetros obrigatórios: id, role

## milestones

### `taiga_milestones_create`

Create a milestone (sprint) with start and finish dates.

Parâmetros obrigatórios: project, name, estimated_start, estimated_finish

### `taiga_milestones_delete`

Delete a milestone. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_milestones_get`

Get a milestone by id.

Parâmetros obrigatórios: id

### `taiga_milestones_list`

List milestones (sprints) of a project, optionally only open or closed.

Parâmetros obrigatórios: —

### `taiga_milestones_stats`

Get milestone statistics.

Parâmetros obrigatórios: id

### `taiga_milestones_unwatch`

Stop watching a milestone.

Parâmetros obrigatórios: id

### `taiga_milestones_update`

Partially update a milestone (name, dates, disponibility, closed).

Parâmetros obrigatórios: id

### `taiga_milestones_watch`

Watch a milestone. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_milestones_watchers`

List milestone watchers.

Parâmetros obrigatórios: id

## project

### `taiga_project_export`

Export a project. Returns the dump (sync) or an accepted export job (async).

Parâmetros obrigatórios: id

### `taiga_project_import`

Import a project from a dump produced by taiga_project_export.

Parâmetros obrigatórios: dump

## projects

### `taiga_projects_create`

Create a Taiga project. Requires at least a name.

Parâmetros obrigatórios: name

### `taiga_projects_create_tag`

Create a tag in a project.

Parâmetros obrigatórios: id, tag

### `taiga_projects_delete`

Delete a project permanently. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_projects_delete_tag`

Delete a project tag.

Parâmetros obrigatórios: id, tag

### `taiga_projects_edit_tag`

Edit a project tag.

Parâmetros obrigatórios: id, from_tag

### `taiga_projects_fans`

List project fans.

Parâmetros obrigatórios: id

### `taiga_projects_get`

Get a project by id.

Parâmetros obrigatórios: id

### `taiga_projects_get_by_slug`

Get a project by its slug.

Parâmetros obrigatórios: slug

### `taiga_projects_issues_stats`

Get issue statistics for a project.

Parâmetros obrigatórios: id

### `taiga_projects_like`

Like a project.

Parâmetros obrigatórios: id

### `taiga_projects_list`

List Taiga projects with optional filters and pagination.

Parâmetros obrigatórios: —

### `taiga_projects_member_stats`

Get per-member statistics for a project.

Parâmetros obrigatórios: id

### `taiga_projects_stats`

Get project statistics.

Parâmetros obrigatórios: id

### `taiga_projects_unlike`

Remove your like from a project.

Parâmetros obrigatórios: id

### `taiga_projects_unwatch`

Stop watching a project.

Parâmetros obrigatórios: id

### `taiga_projects_update`

Partially update a project. `version` must be the current project version.

Parâmetros obrigatórios: id, version

### `taiga_projects_watch`

Watch a project. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_projects_watchers`

List project watchers.

Parâmetros obrigatórios: id

## resolver

### `taiga_resolver_epic`

Resolve an epic reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the epic id is the `epic` field. Prefer `taiga_epics_get_by_ref` when you need the epic itself.

Parâmetros obrigatórios: project, ref

### `taiga_resolver_issue`

Resolve an issue reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the issue id is the `issue` field. Prefer `taiga_issues_get_by_ref` when you need the issue itself.

Parâmetros obrigatórios: project, ref

### `taiga_resolver_milestone`

Resolve a milestone slug to its id using the project slug. Returns Taiga's resolver object containing the resolved milestone id.

Parâmetros obrigatórios: project, slug

### `taiga_resolver_project`

Resolve a project slug to its numeric id. `project` must be the slug, not the numeric id.

Parâmetros obrigatórios: project

### `taiga_resolver_task`

Resolve a task reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the task id is the `task` field. Prefer `taiga_tasks_get_by_ref` when you need the task itself. User story references use `taiga_resolver_userstory` or `taiga_userstories_get_by_ref`.

Parâmetros obrigatórios: project, ref

### `taiga_resolver_userstory`

Resolve a user story reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the user story id is the `us` field. Prefer `taiga_userstories_get_by_ref` when you need the story itself. Task references use `taiga_resolver_task` or `taiga_tasks_get_by_ref`.

Parâmetros obrigatórios: project, ref

### `taiga_resolver_wiki`

Resolve a wiki page slug to its id using the project slug. Returns Taiga's resolver object containing the resolved wiki page id.

Parâmetros obrigatórios: project, slug

## roles

### `taiga_roles_create`

Create a project role with permissions and order.

Parâmetros obrigatórios: project, name

### `taiga_roles_delete`

Delete a role. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_roles_get`

Get a role by id.

Parâmetros obrigatórios: id

### `taiga_roles_list`

List project roles, optionally filtered by project.

Parâmetros obrigatórios: —

### `taiga_roles_update`

Partially update a role.

Parâmetros obrigatórios: id

## search

### `taiga_search`

Search across user stories, tasks, issues and wiki pages of a project. `project` is the numeric project id and the search term goes in `text`.

Parâmetros obrigatórios: project, text

## statuses

### `taiga_statuses_bulk_update_order`

Reorder taxonomy entries using [id, order] pairs.

Parâmetros obrigatórios: resource, project, bulk_orders

### `taiga_statuses_create`

Create an entry in a taxonomy (statuses, types, priorities, severities, points).

Parâmetros obrigatórios: resource, project, name

### `taiga_statuses_delete`

Delete an entry from a taxonomy. Requires TAIGA_ENABLE_DESTRUCTIVE=true and `move_to` (Taiga's `moveTo`) to relocate items.

Parâmetros obrigatórios: resource, id

### `taiga_statuses_get`

Get an entry from a taxonomy by id.

Parâmetros obrigatórios: resource, id

### `taiga_statuses_list`

List a taxonomy: user_story_status, task_status, issue_status, issue_type, priority, severity or points.

Parâmetros obrigatórios: resource

### `taiga_statuses_update`

Partially update an entry in a taxonomy.

Parâmetros obrigatórios: resource, id

## tasks

### `taiga_tasks_attachment_create`

Upload an attachment to a task (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `taiga_tasks_attachment_delete`

Delete a task attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_tasks_attachment_get`

Get a task attachment by id.

Parâmetros obrigatórios: id

### `taiga_tasks_attachment_update`

Update a task attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `taiga_tasks_attachments_list`

List attachments of a task.

Parâmetros obrigatórios: project, object_id

### `taiga_tasks_bulk_create`

Create several tasks from a newline-separated subject list. Taiga requires `milestone_id`; `user_story_id` is sent as `us_id`.

Parâmetros obrigatórios: project_id, bulk_tasks

### `taiga_tasks_create`

Create a task in a project.

Parâmetros obrigatórios: project, subject

### `taiga_tasks_delete`

Delete a task. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_tasks_downvote`

Remove your vote from a task.

Parâmetros obrigatórios: id

### `taiga_tasks_filters_data`

Get the filter options available for tasks of a project.

Parâmetros obrigatórios: id

### `taiga_tasks_get`

Get a task by id.

Parâmetros obrigatórios: id

### `taiga_tasks_get_by_ref`

Get a task by project id and reference number. Prefer this over `taiga_resolver_task` plus `taiga_tasks_get`.

Parâmetros obrigatórios: project, ref

### `taiga_tasks_list`

List tasks of a project with filters and pagination.

Parâmetros obrigatórios: project

### `taiga_tasks_unwatch`

Stop watching a task.

Parâmetros obrigatórios: id

### `taiga_tasks_update`

Partially update a task. `version` must be current.

Parâmetros obrigatórios: id, version

### `taiga_tasks_upvote`

Vote a task.

Parâmetros obrigatórios: id

### `taiga_tasks_voters`

List task voters.

Parâmetros obrigatórios: id

### `taiga_tasks_watch`

Watch a task. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_tasks_watchers`

List task watchers.

Parâmetros obrigatórios: id

## timeline

### `taiga_timeline_profile`

Get the public profile timeline of a user.

Parâmetros obrigatórios: id

### `taiga_timeline_project`

Get the activity timeline of a project.

Parâmetros obrigatórios: id

### `taiga_timeline_user`

Get the activity timeline of a user.

Parâmetros obrigatórios: id

## users

### `taiga_users_contacts`

List contacts of a user.

Parâmetros obrigatórios: id

### `taiga_users_get`

Get a user by id.

Parâmetros obrigatórios: id

### `taiga_users_liked`

List projects liked by a user.

Parâmetros obrigatórios: id

### `taiga_users_list`

List users, optionally filtered by project.

Parâmetros obrigatórios: —

### `taiga_users_me`

Get the authenticated user profile.

Parâmetros obrigatórios: —

### `taiga_users_stats`

Get statistics for a user.

Parâmetros obrigatórios: id

### `taiga_users_voted`

List items voted by a user.

Parâmetros obrigatórios: id

### `taiga_users_watched`

List items watched by a user.

Parâmetros obrigatórios: id

## userstories

### `taiga_userstories_attachment_create`

Upload an attachment to a user story (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `taiga_userstories_attachment_delete`

Delete a user story attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_userstories_attachment_get`

Get a user story attachment by id.

Parâmetros obrigatórios: id

### `taiga_userstories_attachment_update`

Update a user story attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `taiga_userstories_attachments_list`

List attachments of a user story.

Parâmetros obrigatórios: project, object_id

### `taiga_userstories_bulk_create`

Create several user stories from a newline-separated subject list.

Parâmetros obrigatórios: project_id, bulk_stories

### `taiga_userstories_bulk_update_backlog_order`

Reorder several user stories in the backlog.

Parâmetros obrigatórios: project_id, bulk_userstories

### `taiga_userstories_bulk_update_kanban_order`

Reorder several user stories on the kanban board.

Parâmetros obrigatórios: project_id, status_id, bulk_userstories

### `taiga_userstories_bulk_update_milestone`

Move several user stories to a milestone (sprint).

Parâmetros obrigatórios: project_id, milestone_id, bulk_stories

### `taiga_userstories_bulk_update_sprint_order`

Reorder several user stories inside a sprint.

Parâmetros obrigatórios: project_id, milestone_id, bulk_userstories

### `taiga_userstories_create`

Create a user story in a project.

Parâmetros obrigatórios: project, subject

### `taiga_userstories_delete`

Delete a user story. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_userstories_downvote`

Remove your vote from a user story.

Parâmetros obrigatórios: id

### `taiga_userstories_filters_data`

Get the filter options available for user stories of a project.

Parâmetros obrigatórios: id

### `taiga_userstories_get`

Get a user story by id.

Parâmetros obrigatórios: id

### `taiga_userstories_get_by_ref`

Get a user story by project id and reference number. Prefer this over `taiga_resolver_userstory` plus `taiga_userstories_get`.

Parâmetros obrigatórios: project, ref

### `taiga_userstories_list`

List user stories of a project with filters and pagination.

Parâmetros obrigatórios: project

### `taiga_userstories_unwatch`

Stop watching a user story.

Parâmetros obrigatórios: id

### `taiga_userstories_update`

Partially update a user story. `version` must be current.

Parâmetros obrigatórios: id, version

### `taiga_userstories_upvote`

Vote a user story.

Parâmetros obrigatórios: id

### `taiga_userstories_voters`

List user story voters.

Parâmetros obrigatórios: id

### `taiga_userstories_watch`

Watch a user story. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_userstories_watchers`

List user story watchers.

Parâmetros obrigatórios: id

## webhooklogs

### `taiga_webhooklogs_get`

Get a webhook delivery log by id.

Parâmetros obrigatórios: id

### `taiga_webhooklogs_list`

List webhook delivery logs, optionally filtered by webhook.

Parâmetros obrigatórios: —

### `taiga_webhooklogs_resend`

Resend a failed webhook delivery.

Parâmetros obrigatórios: id

## webhooks

### `taiga_webhooks_create`

Create a project webhook.

Parâmetros obrigatórios: project, name, url, key

### `taiga_webhooks_delete`

Delete a webhook. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_webhooks_get`

Get a webhook by id.

Parâmetros obrigatórios: id

### `taiga_webhooks_list`

List webhooks, optionally filtered by project.

Parâmetros obrigatórios: —

### `taiga_webhooks_test`

Send a test payload to a webhook.

Parâmetros obrigatórios: id

### `taiga_webhooks_update`

Partially update a webhook.

Parâmetros obrigatórios: id

## wiki

### `taiga_wiki_attachment_create`

Upload an attachment to a wiki page (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `taiga_wiki_attachment_delete`

Delete a wiki attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_wiki_attachment_update`

Update a wiki attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `taiga_wiki_attachments_list`

List attachments of a wiki page.

Parâmetros obrigatórios: project, object_id

### `taiga_wiki_create`

Create a wiki page with markdown content.

Parâmetros obrigatórios: project, slug, content

### `taiga_wiki_delete`

Delete a wiki page. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_wiki_get`

Get a wiki page by id.

Parâmetros obrigatórios: id

### `taiga_wiki_get_by_slug`

Get a wiki page by slug inside a project.

Parâmetros obrigatórios: slug, project

### `taiga_wiki_links_create`

Create a wiki link.

Parâmetros obrigatórios: project, title, href

### `taiga_wiki_links_delete`

Delete a wiki link. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `taiga_wiki_links_get`

Get a wiki link by id.

Parâmetros obrigatórios: id

### `taiga_wiki_links_list`

List wiki navigation links of a project.

Parâmetros obrigatórios: —

### `taiga_wiki_links_update`

Partially update a wiki link.

Parâmetros obrigatórios: id

### `taiga_wiki_list`

List wiki pages of a project with pagination.

Parâmetros obrigatórios: —

### `taiga_wiki_unwatch`

Stop watching a wiki page.

Parâmetros obrigatórios: id

### `taiga_wiki_update`

Partially update a wiki page. `version` must be current.

Parâmetros obrigatórios: id, version

### `taiga_wiki_watch`

Watch a wiki page. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `taiga_wiki_watchers`

List wiki page watchers.

Parâmetros obrigatórios: id

