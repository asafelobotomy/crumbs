//! The storage tools: drives, big files, the folder map, duplicates and
//! advice, and the previews of what can be done about them.

use super::*;
use crate::cmd::build::storage;

#[tool_router(router = storage_router, vis = "pub(in crate::mcp)")]
impl Server {
    #[tool(
        description = "The mounted drives and how full each is: the data of `crumbs drives --json`.",
        annotations(read_only_hint = true)
    )]
    async fn drives(&self, peer: Peer<RoleServer>) -> Result<CallToolResult, McpError> {
        self.read(peer, storage::drives_data).await
    }

    #[tool(
        description = "Space crumbs sees but leaves to the user or another app, with what to do \
        about it: the data of `crumbs advice --json`.",
        annotations(read_only_hint = true)
    )]
    async fn advice(&self, peer: Peer<RoleServer>) -> Result<CallToolResult, McpError> {
        self.read(peer, storage::advice_data).await
    }

    #[tool(
        description = "The biggest files at home and on the other drives, and how long each was \
        left alone: the data of `crumbs big --json`.",
        annotations(read_only_hint = true)
    )]
    async fn big_files(
        &self,
        Parameters(p): Parameters<BigFilesParams>,
        peer: Peer<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        self.read(peer, move |env| {
            storage::big_data(env, p.min.as_deref(), p.unused_days, p.limit)
        })
        .await
    }

    #[tool(
        description = "Which folders take the space, and which grew since about a week ago: the \
        data of `crumbs map --json`, with fewer folders. Changes none of the user's files; crumbs \
        notes the sizes for the next comparison.",
        annotations(read_only_hint = true)
    )]
    async fn folder_map(
        &self,
        Parameters(p): Parameters<FolderMapParams>,
        peer: Peer<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        self.read(peer, move |env| {
            storage::map_data(env, p.path.as_deref(), p.limit)
        })
        .await
    }

    #[tool(
        description = "Files the user has more than once, byte for byte the same: the data of \
        `crumbs dupes --json`. Reads the files it compares, so it can take minutes; a larger \
        `min` is faster.",
        annotations(read_only_hint = true)
    )]
    async fn duplicates(
        &self,
        Parameters(p): Parameters<DuplicatesParams>,
        peer: Peer<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        self.read(peer, move |env| {
            storage::dupes_data(env, p.min.as_deref(), p.limit)
        })
        .await
    }

    #[tool(
        description = "What moving one big file to the trash would do: the plan, a `plan_id` for \
        `apply`, and the preview the CLI shows. Changes nothing.",
        annotations(read_only_hint = true)
    )]
    async fn preview_big_trash(
        &self,
        Parameters(p): Parameters<PreviewBigTrashParams>,
        peer: Peer<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        self.preview(peer, move |env| {
            let built = storage::big_trash(env, &p.path, p.min.as_deref())?;
            Ok(Preview::of_plans(env, built))
        })
        .await
    }

    #[tool(
        description = "What moving one copy of a file to the trash would do, while another copy \
        stays: the plan, a `plan_id` for `apply`, and the preview the CLI shows. Changes nothing.",
        annotations(read_only_hint = true)
    )]
    async fn preview_duplicate_trash(
        &self,
        Parameters(p): Parameters<PreviewDuplicateTrashParams>,
        peer: Peer<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        self.preview(peer, move |env| {
            let (built, copy) = storage::dupes_trash(env, &p.path, &p.keep)?;
            let mut preview = Preview::of_plans(env, built);
            if let PlanPayload::Plans(targets) = preview.payload {
                preview.payload = PlanPayload::TrashCopy { targets, copy };
            }
            Ok(preview)
        })
        .await
    }

    #[tool(
        description = "What storing identical files once would free, on a Btrfs or XFS drive; every \
        copy stays where it is: the `groups`, a `plan_id` for `apply`, and the preview the CLI \
        shows. Compares files as `duplicates` does. Changes nothing.",
        annotations(read_only_hint = true)
    )]
    async fn preview_duplicates_share(
        &self,
        Parameters(p): Parameters<PreviewDuplicatesShareParams>,
        peer: Peer<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        self.preview(peer, move |env| {
            let draft = storage::dupes_share(env, p.path.as_deref(), p.min.as_deref())?;
            Ok(Preview {
                data: json!({ "groups": draft.groups, "report": null }),
                preview_text: format!("{}{}", draft.preview_text, notes_text(&draft.errors)),
                needs_admin: false,
                has_actions: true,
                payload: PlanPayload::Share(draft.groups),
                cli_command: draft.cli_command,
                errors: draft.errors,
            })
        })
        .await
    }
}
