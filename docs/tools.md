# Referência de tools

189 tools. Gerado a partir do catálogo em tempo de execução — não edite à mão.

Regenere com `UPDATE_DOCS=1 cargo test --test docs` após mudar nomes, descrições ou parâmetros.

> A partir da 1.0.0 estes nomes e schemas são o contrato público. Veja [STABILITY.md](STABILITY.md).

## custom

### `custom_attributes_create`

Create a custom attribute definition for an entity.

Parâmetros obrigatórios: entity, project, name

### `custom_attributes_delete`

Delete a custom attribute definition. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: entity, id

### `custom_attributes_get`

Get a custom attribute definition by id.

Parâmetros obrigatórios: entity, id

### `custom_attributes_list`

List custom attribute definitions for epic, userstory, task or issue.

Parâmetros obrigatórios: entity

### `custom_attributes_update`

Partially update a custom attribute definition.

Parâmetros obrigatórios: entity, id

### `custom_attributes_values_get`

Get the custom attribute values of a specific epic, user story, task or issue.

Parâmetros obrigatórios: entity, id

### `custom_attributes_values_update`

Update custom attribute values. `version` must be current.

Parâmetros obrigatórios: entity, id, version, attributes_values

## epics

### `epics_attachment_create`

Upload an attachment to an epic (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `epics_attachment_delete`

Delete an epic attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `epics_attachment_get`

Get an epic attachment by id.

Parâmetros obrigatórios: id

### `epics_attachment_update`

Update an epic attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `epics_attachments_list`

List attachments of an epic.

Parâmetros obrigatórios: project, object_id

### `epics_bulk_create`

Create several epics from a newline-separated subject list.

Parâmetros obrigatórios: project_id, bulk_epics

### `epics_create`

Create an epic in a project.

Parâmetros obrigatórios: project, subject

### `epics_delete`

Delete an epic. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `epics_downvote`

Remove your vote from an epic.

Parâmetros obrigatórios: id

### `epics_filters_data`

Get the filter options available for epics of a project.

Parâmetros obrigatórios: id

### `epics_get`

Get an epic by id.

Parâmetros obrigatórios: id

### `epics_get_by_ref`

Get an epic by project id and reference number. Prefer this over `resolver_epic` plus `epics_get`.

Parâmetros obrigatórios: project, ref

### `epics_list`

List epics by project (id or slug) with filters and pagination.

Parâmetros obrigatórios: —

### `epics_related_userstories_add`

Relate an existing user story to an epic.

Parâmetros obrigatórios: epic_id, user_story

### `epics_related_userstories_bulk_create`

Create user stories from a newline-separated list and relate them to an epic.

Parâmetros obrigatórios: epic_id, project_id, bulk_userstories

### `epics_related_userstories_list`

List the user stories related to an epic.

Parâmetros obrigatórios: epic_id

### `epics_related_userstories_remove`

Unlink a user story from an epic (reversible).

Parâmetros obrigatórios: epic_id, userstory_id

### `epics_unwatch`

Stop watching an epic.

Parâmetros obrigatórios: id

### `epics_update`

Partially update an epic. `version` must be current.

Parâmetros obrigatórios: id, version

### `epics_upvote`

Vote an epic.

Parâmetros obrigatórios: id

### `epics_voters`

List epic voters.

Parâmetros obrigatórios: id

### `epics_watch`

Watch an epic. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `epics_watchers`

List epic watchers.

Parâmetros obrigatórios: id

## history

### `history_comment_create`

Add a comment to an entity (posted through a PATCH with the current version).

Parâmetros obrigatórios: entity, id, comment, version

### `history_comment_delete`

Delete a history comment (reversible with undelete).

Parâmetros obrigatórios: entity, id, comment_id

### `history_comment_edit`

Edit a history comment.

Parâmetros obrigatórios: entity, id, comment_id, comment

### `history_comment_undelete`

Restore a deleted comment.

Parâmetros obrigatórios: entity, id, comment_id

### `history_comment_versions`

List the versions of a history comment.

Parâmetros obrigatórios: entity, id, comment_id

### `history_get`

Get the change history of a user story, task, issue or wiki page.

Parâmetros obrigatórios: entity, id

## issues

### `issues_attachment_create`

Upload an attachment to an issue (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `issues_attachment_delete`

Delete an issue attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `issues_attachment_get`

Get an issue attachment by id.

Parâmetros obrigatórios: id

### `issues_attachment_update`

Update an issue attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `issues_attachments_list`

List attachments of an issue.

Parâmetros obrigatórios: project, object_id

### `issues_bulk_create`

Create several issues from a newline-separated subject list.

Parâmetros obrigatórios: project_id, bulk_issues

### `issues_create`

Create an issue in a project.

Parâmetros obrigatórios: project, subject

### `issues_delete`

Delete an issue. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `issues_downvote`

Remove your vote from an issue.

Parâmetros obrigatórios: id

### `issues_filters_data`

Get the filter options available for issues of a project.

Parâmetros obrigatórios: id

### `issues_get`

Get an issue by id.

Parâmetros obrigatórios: id

### `issues_get_by_ref`

Get an issue by project id and reference number. Prefer this over `resolver_issue` plus `issues_get`.

Parâmetros obrigatórios: project, ref

### `issues_list`

List issues of a project with filters and pagination.

Parâmetros obrigatórios: project

### `issues_unwatch`

Stop watching an issue.

Parâmetros obrigatórios: id

### `issues_update`

Partially update an issue. `version` must be current.

Parâmetros obrigatórios: id, version

### `issues_upvote`

Vote an issue.

Parâmetros obrigatórios: id

### `issues_voters`

List issue voters.

Parâmetros obrigatórios: id

### `issues_watch`

Watch an issue. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `issues_watchers`

List issue watchers.

Parâmetros obrigatórios: id

## memberships

### `memberships_bulk_create`

Invite several users to a project at once.

Parâmetros obrigatórios: project_id, bulk_memberships

### `memberships_create`

Invite a user (username or email) to a project with a role.

Parâmetros obrigatórios: project, role, username

### `memberships_delete`

Remove a member from a project (reversible by inviting again).

Parâmetros obrigatórios: id

### `memberships_get`

Get a membership by id.

Parâmetros obrigatórios: id

### `memberships_list`

List project memberships, optionally filtered by project or role.

Parâmetros obrigatórios: —

### `memberships_update`

Change the role of a member.

Parâmetros obrigatórios: id, role

## milestones

### `milestones_create`

Create a milestone (sprint) with start and finish dates.

Parâmetros obrigatórios: project, name, estimated_start, estimated_finish

### `milestones_delete`

Delete a milestone. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `milestones_get`

Get a milestone by id.

Parâmetros obrigatórios: id

### `milestones_list`

List milestones (sprints) of a project, optionally only open or closed.

Parâmetros obrigatórios: —

### `milestones_stats`

Get milestone statistics.

Parâmetros obrigatórios: id

### `milestones_unwatch`

Stop watching a milestone.

Parâmetros obrigatórios: id

### `milestones_update`

Partially update a milestone (name, dates, disponibility, closed).

Parâmetros obrigatórios: id

### `milestones_watch`

Watch a milestone. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `milestones_watchers`

List milestone watchers.

Parâmetros obrigatórios: id

## project

### `project_export`

Export a project. Returns the dump (sync) or an accepted export job (async).

Parâmetros obrigatórios: id

### `project_import`

Import a project from a dump produced by project_export.

Parâmetros obrigatórios: dump

## projects

### `projects_create`

Create a Taiga project. Requires at least a name.

Parâmetros obrigatórios: name

### `projects_create_tag`

Create a tag in a project.

Parâmetros obrigatórios: id, tag

### `projects_delete`

Delete a project permanently. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `projects_delete_tag`

Delete a project tag. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id, tag

### `projects_edit_tag`

Edit a project tag.

Parâmetros obrigatórios: id, from_tag

### `projects_fans`

List project fans.

Parâmetros obrigatórios: id

### `projects_get`

Get a project by id.

Parâmetros obrigatórios: id

### `projects_get_by_slug`

Get a project by its slug.

Parâmetros obrigatórios: slug

### `projects_issues_stats`

Get issue statistics for a project.

Parâmetros obrigatórios: id

### `projects_like`

Like a project.

Parâmetros obrigatórios: id

### `projects_list`

List Taiga projects with optional filters and pagination.

Parâmetros obrigatórios: —

### `projects_member_stats`

Get per-member statistics for a project.

Parâmetros obrigatórios: id

### `projects_stats`

Get project statistics.

Parâmetros obrigatórios: id

### `projects_unlike`

Remove your like from a project.

Parâmetros obrigatórios: id

### `projects_unwatch`

Stop watching a project.

Parâmetros obrigatórios: id

### `projects_update`

Partially update a project. `version` must be the current project version.

Parâmetros obrigatórios: id, version

### `projects_watch`

Watch a project. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `projects_watchers`

List project watchers.

Parâmetros obrigatórios: id

## resolver

### `resolver_epic`

Resolve an epic reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the epic id is the `epic` field. Prefer `epics_get_by_ref` when you need the epic itself.

Parâmetros obrigatórios: project, ref

### `resolver_issue`

Resolve an issue reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the issue id is the `issue` field. Prefer `issues_get_by_ref` when you need the issue itself.

Parâmetros obrigatórios: project, ref

### `resolver_milestone`

Resolve a milestone slug to its id using the project slug. Returns Taiga's resolver object containing the resolved milestone id.

Parâmetros obrigatórios: project, slug

### `resolver_project`

Resolve a project slug to its numeric id. `project` must be the slug, not the numeric id.

Parâmetros obrigatórios: project

### `resolver_task`

Resolve a task reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the task id is the `task` field. Prefer `tasks_get_by_ref` when you need the task itself. User story references use `resolver_userstory` or `userstories_get_by_ref`.

Parâmetros obrigatórios: project, ref

### `resolver_userstory`

Resolve a user story reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the user story id is the `us` field. Prefer `userstories_get_by_ref` when you need the story itself. Task references use `resolver_task` or `tasks_get_by_ref`.

Parâmetros obrigatórios: project, ref

### `resolver_wiki`

Resolve a wiki page slug to its id using the project slug. Returns Taiga's resolver object containing the resolved wiki page id.

Parâmetros obrigatórios: project, slug

## roles

### `roles_create`

Create a project role with permissions and order.

Parâmetros obrigatórios: project, name

### `roles_delete`

Delete a role. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `roles_get`

Get a role by id.

Parâmetros obrigatórios: id

### `roles_list`

List project roles, optionally filtered by project.

Parâmetros obrigatórios: —

### `roles_update`

Partially update a role.

Parâmetros obrigatórios: id

## search

### `search`

Search across user stories, tasks, issues and wiki pages of a project. `project` is the numeric project id and the search term goes in `text`.

Parâmetros obrigatórios: project, text

## statuses

### `statuses_bulk_update_order`

Reorder taxonomy entries using [id, order] pairs.

Parâmetros obrigatórios: resource, project, bulk_orders

### `statuses_create`

Create an entry in a taxonomy (statuses, types, priorities, severities, points).

Parâmetros obrigatórios: resource, project, name

### `statuses_delete`

Delete an entry from a taxonomy. Requires TAIGA_ENABLE_DESTRUCTIVE=true and `move_to` (Taiga's `moveTo`) to relocate items.

Parâmetros obrigatórios: resource, id

### `statuses_get`

Get an entry from a taxonomy by id.

Parâmetros obrigatórios: resource, id

### `statuses_list`

List a taxonomy. `resource` accepts: user_story_status, task_status, issue_status, epic_status, issue_type, priority, severity, points.

Parâmetros obrigatórios: resource

### `statuses_update`

Partially update an entry in a taxonomy.

Parâmetros obrigatórios: resource, id

## tasks

### `tasks_attachment_create`

Upload an attachment to a task (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `tasks_attachment_delete`

Delete a task attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `tasks_attachment_get`

Get a task attachment by id.

Parâmetros obrigatórios: id

### `tasks_attachment_update`

Update a task attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `tasks_attachments_list`

List attachments of a task.

Parâmetros obrigatórios: project, object_id

### `tasks_bulk_create`

Create several tasks from a newline-separated subject list. Taiga requires `milestone_id`; `user_story_id` is sent as `us_id`.

Parâmetros obrigatórios: project_id, bulk_tasks

### `tasks_create`

Create a task in a project.

Parâmetros obrigatórios: project, subject

### `tasks_delete`

Delete a task. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `tasks_downvote`

Remove your vote from a task.

Parâmetros obrigatórios: id

### `tasks_filters_data`

Get the filter options available for tasks of a project.

Parâmetros obrigatórios: id

### `tasks_get`

Get a task by id.

Parâmetros obrigatórios: id

### `tasks_get_by_ref`

Get a task by project id and reference number. Prefer this over `resolver_task` plus `tasks_get`.

Parâmetros obrigatórios: project, ref

### `tasks_list`

List tasks of a project with filters and pagination.

Parâmetros obrigatórios: project

### `tasks_unwatch`

Stop watching a task.

Parâmetros obrigatórios: id

### `tasks_update`

Partially update a task. `version` must be current.

Parâmetros obrigatórios: id, version

### `tasks_upvote`

Vote a task.

Parâmetros obrigatórios: id

### `tasks_voters`

List task voters.

Parâmetros obrigatórios: id

### `tasks_watch`

Watch a task. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `tasks_watchers`

List task watchers.

Parâmetros obrigatórios: id

## timeline

### `timeline_profile`

Get the public profile timeline of a user.

Parâmetros obrigatórios: id

### `timeline_project`

Get the activity timeline of a project.

Parâmetros obrigatórios: id

### `timeline_user`

Get the activity timeline of a user.

Parâmetros obrigatórios: id

## users

### `users_contacts`

List contacts of a user.

Parâmetros obrigatórios: id

### `users_get`

Get a user by id.

Parâmetros obrigatórios: id

### `users_liked`

List projects liked by a user.

Parâmetros obrigatórios: id

### `users_list`

List users, optionally filtered by project.

Parâmetros obrigatórios: —

### `users_me`

Get the authenticated user profile.

Parâmetros obrigatórios: —

### `users_stats`

Get statistics for a user.

Parâmetros obrigatórios: id

### `users_voted`

List items voted by a user.

Parâmetros obrigatórios: id

### `users_watched`

List items watched by a user.

Parâmetros obrigatórios: id

## userstories

### `userstories_attachment_create`

Upload an attachment to a user story (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `userstories_attachment_delete`

Delete a user story attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `userstories_attachment_get`

Get a user story attachment by id.

Parâmetros obrigatórios: id

### `userstories_attachment_update`

Update a user story attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `userstories_attachments_list`

List attachments of a user story.

Parâmetros obrigatórios: project, object_id

### `userstories_bulk_create`

Create several user stories from a newline-separated subject list.

Parâmetros obrigatórios: project_id, bulk_stories

### `userstories_bulk_update_backlog_order`

Reorder several user stories in the backlog.

Parâmetros obrigatórios: project_id, bulk_userstories

### `userstories_bulk_update_kanban_order`

Reorder several user stories on the kanban board.

Parâmetros obrigatórios: project_id, status_id, bulk_userstories

### `userstories_bulk_update_milestone`

Move several user stories to a milestone (sprint).

Parâmetros obrigatórios: project_id, milestone_id, bulk_stories

### `userstories_bulk_update_sprint_order`

Reorder several user stories inside a sprint.

Parâmetros obrigatórios: project_id, milestone_id, bulk_userstories

### `userstories_create`

Create a user story in a project.

Parâmetros obrigatórios: project, subject

### `userstories_delete`

Delete a user story. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `userstories_downvote`

Remove your vote from a user story.

Parâmetros obrigatórios: id

### `userstories_filters_data`

Get the filter options available for user stories of a project.

Parâmetros obrigatórios: id

### `userstories_get`

Get a user story by id.

Parâmetros obrigatórios: id

### `userstories_get_by_ref`

Get a user story by project id and reference number. Prefer this over `resolver_userstory` plus `userstories_get`.

Parâmetros obrigatórios: project, ref

### `userstories_list`

List user stories of a project with filters and pagination.

Parâmetros obrigatórios: project

### `userstories_unwatch`

Stop watching a user story.

Parâmetros obrigatórios: id

### `userstories_update`

Partially update a user story. `version` must be current.

Parâmetros obrigatórios: id, version

### `userstories_upvote`

Vote a user story.

Parâmetros obrigatórios: id

### `userstories_voters`

List user story voters.

Parâmetros obrigatórios: id

### `userstories_watch`

Watch a user story. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `userstories_watchers`

List user story watchers.

Parâmetros obrigatórios: id

## webhooklogs

### `webhooklogs_get`

Get a webhook delivery log by id.

Parâmetros obrigatórios: id

### `webhooklogs_list`

List webhook delivery logs, optionally filtered by webhook.

Parâmetros obrigatórios: —

### `webhooklogs_resend`

Resend a failed webhook delivery.

Parâmetros obrigatórios: id

## webhooks

### `webhooks_create`

Create a project webhook.

Parâmetros obrigatórios: project, name, url, key

### `webhooks_delete`

Delete a webhook. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `webhooks_get`

Get a webhook by id.

Parâmetros obrigatórios: id

### `webhooks_list`

List webhooks, optionally filtered by project.

Parâmetros obrigatórios: —

### `webhooks_test`

Send a test payload to a webhook.

Parâmetros obrigatórios: id

### `webhooks_update`

Partially update a webhook.

Parâmetros obrigatórios: id

## wiki

### `wiki_attachment_create`

Upload an attachment to a wiki page (file_path or content_base64).

Parâmetros obrigatórios: project, object_id

### `wiki_attachment_delete`

Delete a wiki attachment. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `wiki_attachment_update`

Update a wiki attachment description or deprecation flag.

Parâmetros obrigatórios: id

### `wiki_attachments_list`

List attachments of a wiki page.

Parâmetros obrigatórios: project, object_id

### `wiki_create`

Create a wiki page with markdown content.

Parâmetros obrigatórios: project, slug, content

### `wiki_delete`

Delete a wiki page. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `wiki_get`

Get a wiki page by id.

Parâmetros obrigatórios: id

### `wiki_get_by_slug`

Get a wiki page by slug inside a project.

Parâmetros obrigatórios: slug, project

### `wiki_links_create`

Create a wiki link.

Parâmetros obrigatórios: project, title, href

### `wiki_links_delete`

Delete a wiki link. Requires TAIGA_ENABLE_DESTRUCTIVE=true.

Parâmetros obrigatórios: id

### `wiki_links_get`

Get a wiki link by id.

Parâmetros obrigatórios: id

### `wiki_links_list`

List wiki navigation links of a project.

Parâmetros obrigatórios: —

### `wiki_links_update`

Partially update a wiki link.

Parâmetros obrigatórios: id

### `wiki_list`

List wiki pages of a project with pagination.

Parâmetros obrigatórios: —

### `wiki_unwatch`

Stop watching a wiki page.

Parâmetros obrigatórios: id

### `wiki_update`

Partially update a wiki page. `version` must be current.

Parâmetros obrigatórios: id, version

### `wiki_watch`

Watch a wiki page. notify_level: 1 = all, 2 = involved, 3 = none.

Parâmetros obrigatórios: id

### `wiki_watchers`

List wiki page watchers.

Parâmetros obrigatórios: id

