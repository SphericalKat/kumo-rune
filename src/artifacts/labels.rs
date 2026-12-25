//! The default copy and label lookups.

use super::types::TokenScope;
use super::util;

/// The copy for the changed-file status badges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStatusLabels {
    /// The label text for added.
    pub added: String,
    /// The label text for modified.
    pub modified: String,
    /// The label text for deleted.
    pub deleted: String,
    /// The label text for renamed.
    pub renamed: String,
}

/// The copy for the token state badges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenStateLabels {
    /// The label text for active.
    pub active: String,
    /// The label text for expired.
    pub expired: String,
    /// The label text for revoked.
    pub revoked: String,
}

/// Every string the Artifacts block shows.
///
/// Change fields or replace a formatter to translate the block. Every field is
/// public, so one demo can override some labels without building a new struct.
/// Formatter fields take a function pointer or a non-capturing closure.
#[derive(Clone, Debug)]
pub struct Labels {
    // Shared
    /// The label text for loading.
    pub loading: String,
    /// The label text for something went wrong.
    pub something_went_wrong: String,
    /// The label text for action unavailable.
    pub action_unavailable: String,
    /// The label text for permission denied.
    pub permission_denied: String,
    /// The label text for search unavailable.
    pub search_unavailable: String,
    /// The label text for access denied.
    pub access_denied: String,
    /// The label text for temporarily unavailable.
    pub temporarily_unavailable: String,
    /// The label text for missing resource.
    pub missing_resource: String,
    /// The label text for refresh failed.
    pub refresh_failed: String,
    /// The label text for search failed.
    pub search_failed: String,
    /// The label text for retry page.
    pub retry_page: String,
    /// The label text for retry commits.
    pub retry_commits: String,
    /// The label text for create from scratch.
    pub create_from_scratch: String,
    /// The label text for import from existing.
    pub import_from_existing: String,
    /// The label text for import existing.
    pub import_existing: String,
    /// The label text for search repositories.
    pub search_repositories: String,
    /// The label text for try again.
    pub try_again: String,
    /// The label text for load more.
    pub load_more: String,

    // Repository list
    /// The label text for repositories.
    pub repositories: String,
    /// The label text for new repository.
    pub new_repository: String,
    /// The label text for partial repositories.
    pub partial_repositories: String,
    /// The label text for partial list title.
    pub partial_list_title: String,
    /// The label text for partial list hint.
    pub partial_list_hint: String,
    /// The label text for partial search title.
    pub partial_search_title: String,
    /// The label text for partial search hint.
    pub partial_search_hint: String,
    /// The label text for load repositories failed.
    pub load_repositories_failed: String,
    /// The label text for load more repositories failed.
    pub load_more_repositories_failed: String,
    /// The label text for no repositories.
    pub no_repositories: String,
    /// The label text for no repositories can create.
    pub no_repositories_can_create: String,
    /// The label text for no repositories hint.
    pub no_repositories_hint: String,
    /// The label text for no pushes.
    pub no_pushes: String,

    // Create form
    /// The label text for how to start.
    pub how_to_start: String,
    /// The label text for start empty.
    pub start_empty: String,
    /// The label text for start import.
    pub start_import: String,
    /// The label text for source URL.
    pub source_url: String,
    /// The label text for source URL rule.
    pub source_url_rule: String,
    /// The label text for branch.
    pub branch: String,
    /// The label text for branch placeholder.
    pub branch_placeholder: String,
    /// The label text for name.
    pub name: String,
    /// The label text for name rule.
    pub name_rule: String,
    /// The label text for description.
    pub description: String,
    /// The label text for cancel.
    pub cancel: String,
    /// The label text for create repository.
    pub create_repository: String,
    /// The label text for import repository.
    pub import_repository: String,
    /// The label text for create failed.
    pub create_failed: String,
    /// The label text for import failed.
    pub import_failed: String,

    // Repository header and actions
    /// The label text for switch repository.
    pub switch_repository: String,
    /// The label text for all repositories.
    pub all_repositories: String,
    /// The label text for repository crumbs.
    pub repository_crumbs: String,
    /// The label text for back to repositories.
    pub back_to_repositories: String,
    /// The label text for fork.
    pub fork: String,
    /// The label text for fork name.
    pub fork_name: String,
    /// The label text for fork repository.
    pub fork_repository: String,
    /// The label text for fork failed.
    pub fork_failed: String,
    /// The label text for delete.
    pub delete: String,
    /// The label text for repository actions.
    pub repository_actions: String,
    /// The label text for close.
    pub close: String,
    /// The label text for delete description.
    pub delete_description: String,
    /// The label text for delete confirm label.
    pub delete_confirm_label: String,
    /// The label text for keep repository.
    pub keep_repository: String,
    /// The label text for delete repository.
    pub delete_repository: String,
    /// The label text for delete failed.
    pub delete_failed: String,
    /// The label text for show more.
    pub show_more: String,
    /// The label text for show less.
    pub show_less: String,

    // Clone menu
    /// The label text for clone.
    pub clone: String,
    /// The label text for copy clone command.
    pub copy_clone_command: String,
    /// The label text for no remote.
    pub no_remote: String,
    /// The label text for no remote description.
    pub no_remote_description: String,
    /// The label text for Git URL.
    pub git_url: String,
    /// The label text for token failed.
    pub token_failed: String,
    /// The label text for copied.
    pub copied: String,

    // Tabs and path bar
    /// The label text for repository tabs.
    pub repository_tabs: String,
    /// The label text for files.
    pub files: String,
    /// The label text for collapse file sidebar.
    pub collapse_file_sidebar: String,
    /// The label text for expand file sidebar.
    pub expand_file_sidebar: String,
    /// The label text for commits.
    pub commits: String,
    /// The label text for tokens.
    pub tokens: String,
    /// The label text for path.
    pub path: String,
    /// The label text for parent folders.
    pub parent_folders: String,
    /// The label text for find file.
    pub find_file: String,
    /// The label text for branch or tag.
    pub branch_or_tag: String,
    /// The label text for branches.
    pub branches: String,
    /// The label text for tags.
    pub tags: String,
    /// The label text for commit ref.
    pub commit_ref: String,
    /// The label text for find ref.
    pub find_ref: String,
    /// The label text for no ref matches.
    pub no_ref_matches: String,
    /// The label text for refs failed.
    pub refs_failed: String,
    /// The label text for switch branch.
    pub switch_branch: String,
    /// The label text for default branch.
    pub default_branch: String,
    /// The label text for recent files.
    pub recent_files: String,

    // Files
    /// The label text for list files failed.
    pub list_files_failed: String,
    /// The label text for empty repository.
    pub empty_repository: String,
    /// The label text for clone hint.
    pub clone_hint: String,
    /// The label text for empty repository hint.
    pub empty_repository_hint: String,
    /// The label text for empty folder.
    pub empty_folder: String,
    /// The label text for submodule.
    pub submodule: String,
    /// The label text for symlink.
    pub symlink: String,

    // File view
    /// The label text for view.
    pub view: String,
    /// The label text for preview.
    pub preview: String,
    /// The label text for code.
    pub code: String,
    /// The label text for copy failed.
    pub copy_failed: String,
    /// The label text for clone copy failed.
    pub clone_copy_failed: String,
    /// The label text for copy path.
    pub copy_path: String,
    /// The label text for download.
    pub download: String,
    /// The label text for binary file.
    pub binary_file: String,
    /// The label text for binary file hint.
    pub binary_file_hint: String,
    /// The label text for binary no download.
    pub binary_no_download: String,
    /// The label text for open as plain text.
    pub open_as_plain_text: String,
    /// The label text for large file hint.
    pub large_file_hint: String,
    /// The label text for view raw.
    pub view_raw: String,
    /// The label text for PDF too large.
    pub pdf_too_large: String,
    /// The label text for show anyway.
    pub show_anyway: String,
    /// The label text for loading preview.
    pub loading_preview: String,
    /// The label text for preview failed.
    pub preview_failed: String,
    /// The label text for show code.
    pub show_code: String,
    /// The label text for show preview.
    pub show_preview: String,
    /// The label text for file actions.
    pub file_actions: String,
    /// The label text for image.
    pub image: String,
    /// The label text for table.
    pub table: String,
    /// The label text for no message.
    pub no_message: String,

    // Finder
    /// The label text for find file by name.
    pub find_file_by_name: String,
    /// The label text for cancel search.
    pub cancel_search: String,
    /// The label text for read file list failed.
    pub read_file_list_failed: String,
    /// The label text for read mobile tree failed.
    pub read_mobile_tree_failed: String,
    /// The label text for file list inline error.
    pub file_list_inline_error: String,
    /// The label text for file notifications.
    pub file_notifications: String,
    /// The label text for dismiss.
    pub dismiss: String,
    /// The label text for retrying.
    pub retrying: String,
    /// The label text for search too large.
    pub search_too_large: String,
    /// The label text for reading file list.
    pub reading_file_list: String,
    /// The label text for keep searching.
    pub keep_searching: String,

    // Commits
    /// The label text for load commits failed.
    pub load_commits_failed: String,
    /// The label text for load more commits failed.
    pub load_more_commits_failed: String,
    /// The label text for no commits.
    pub no_commits: String,
    /// The label text for no commits hint.
    pub no_commits_hint: String,
    /// The label text for browse files.
    pub browse_files: String,
    /// The label text for agent.
    pub agent: String,

    // One commit
    /// The label text for all commits.
    pub all_commits: String,
    /// The label text for load commit failed.
    pub load_commit_failed: String,
    /// The label text for parent missing.
    pub parent_missing: String,
    /// The label text for parent.
    pub parent: String,
    /// The label text for first commit.
    pub first_commit: String,
    /// The label text for no files changed.
    pub no_files_changed: String,
    /// The label text for too many files changed.
    pub too_many_files_changed: String,
    /// The label text for changed files.
    pub changed_files: String,
    /// The label text for file status.
    pub file_status: FileStatusLabels,

    // Diffs
    /// The label text for diff options.
    pub diff_options: String,
    /// The label text for diff layout.
    pub diff_layout: String,
    /// The label text for diff unified.
    pub diff_unified: String,
    /// The label text for diff split.
    pub diff_split: String,
    /// The label text for line added.
    pub line_added: String,
    /// The label text for line removed.
    pub line_removed: String,
    /// The label text for expand up.
    pub expand_up: String,
    /// The label text for expand down.
    pub expand_down: String,
    /// The label text for expand all.
    pub expand_all: String,
    /// The label text for diff binary.
    pub diff_binary: String,
    /// The label text for diff too large.
    pub diff_too_large: String,
    /// The label text for diff rename only.
    pub diff_rename_only: String,
    /// The label text for diff empty.
    pub diff_empty: String,
    /// The label text for approximate diff.
    pub approximate_diff: String,
    /// The label text for approximate diff note.
    pub approximate_diff_note: String,
    /// The label text for collapse all files.
    pub collapse_all_files: String,
    /// The label text for expand all files.
    pub expand_all_files: String,
    /// The label text for load diff failed.
    pub load_diff_failed: String,

    // Compare
    /// The label text for compare.
    pub compare: String,
    /// The label text for compare title.
    pub compare_title: String,
    /// The label text for compare base.
    pub compare_base: String,
    /// The label text for compare head.
    pub compare_head: String,
    /// The label text for compare failed.
    pub compare_failed: String,
    /// The label text for compare empty.
    pub compare_empty: String,
    /// The label text for compare empty hint.
    pub compare_empty_hint: String,
    /// The label text for compare nothing hint.
    pub compare_nothing_hint: String,
    /// The label text for compare files.
    pub compare_files: String,
    /// The label text for compare commits.
    pub compare_commits: String,
    /// The label text for compare views.
    pub compare_views: String,

    // Tokens
    /// The label text for load tokens failed.
    pub load_tokens_failed: String,
    /// The label text for no tokens.
    pub no_tokens: String,
    /// The label text for no tokens hint.
    pub no_tokens_hint: String,
    /// The label text for token state.
    pub token_state: TokenStateLabels,
    /// The label text for revoke.
    pub revoke: String,
    /// The label text for token actions.
    pub token_actions: String,
    /// The label text for revoke token title.
    pub revoke_token_title: String,
    /// The label text for revoke token hint.
    pub revoke_token_hint: String,
    /// The label text for revoke token.
    pub revoke_token: String,
    /// The label text for keep.
    pub keep: String,
    /// The label text for revoke failed.
    pub revoke_failed: String,

    // Formatters
    /// The label text for match count.
    pub match_count: fn(usize, usize) -> String,
    /// The label text for time ago.
    pub time_ago: fn(i64) -> String,
    /// The label text for no repository matches.
    pub no_repository_matches: fn(&str) -> String,
    /// The label text for pushed.
    pub pushed: fn(&str) -> String,
    /// The label text for open failed.
    pub open_failed: fn(&str) -> String,
    /// The label text for fork title.
    pub fork_title: fn(&str) -> String,
    /// The label text for copy to clipboard.
    pub copy_to_clipboard: fn(&str) -> String,
    /// The label text for delete label.
    pub delete_label: fn(&str) -> String,
    /// The label text for clone title.
    pub clone_title: fn(&str) -> String,
    /// The label text for clone description.
    pub clone_description: fn(TokenScope) -> String,
    /// The label text for copy row.
    pub copy_row: fn(&str) -> String,
    /// The label text for copied until.
    pub copied_until: fn(&str) -> String,
    /// The label text for ref button.
    pub ref_button: fn(&str) -> String,
    /// The label text for files button.
    pub files_button: fn(&str) -> String,
    /// The label text for file sheet description.
    pub file_sheet_description: fn(&str, usize) -> String,
    /// The label text for open folder failed.
    pub open_folder_failed: fn(&str) -> String,
    /// The label text for open file failed.
    pub open_file_failed: fn(&str) -> String,
    /// The label text for lines.
    pub lines: fn(usize) -> String,
    /// The label text for contents of.
    pub contents_of: fn(&str) -> String,
    /// The label text for showing rows.
    pub showing_rows: fn(usize, usize) -> String,
    /// The label text for JSON entries.
    pub json_entries: fn(usize, bool) -> String,
    /// The label text for showing JSON entries.
    pub showing_json_entries: fn(usize, usize, bool) -> String,
    /// The label text for hidden entries.
    pub hidden_entries: fn(usize) -> String,
    /// The label text for more JSON entries.
    pub more_json_entries: fn(usize) -> String,
    /// The label text for showing lines.
    pub showing_lines: fn(usize, usize) -> String,
    /// The label text for show all lines.
    pub show_all_lines: fn(usize) -> String,
    /// The label text for PDF limit.
    pub pdf_limit: fn(u64, Option<&str>) -> String,
    /// The label text for too large to preview.
    pub too_large_to_preview: fn(&str) -> String,
    /// The label text for readme failed.
    pub readme_failed: fn(&str) -> String,
    /// The label text for reveal in tree.
    pub reveal_in_tree: fn(&str) -> String,
    /// The label text for file count.
    pub file_count: fn(usize) -> String,
    /// The label text for no file matches.
    pub no_file_matches: fn(&str) -> String,
    /// The label text for no match in folders.
    pub no_match_in_folders: fn(usize) -> String,
    /// The label text for committed.
    pub committed: fn(&str) -> String,
    /// The label text for browse files at.
    pub browse_files_at: fn(&str) -> String,
    /// The label text for files changed.
    pub files_changed: fn(usize) -> String,
    /// The label text for files changed at least.
    pub files_changed_at_least: fn(usize) -> String,
    /// The label text for changes to.
    pub changes_to: fn(&str) -> String,
    /// The label text for diff old side.
    pub diff_old_side: fn(&str) -> String,
    /// The label text for diff new side.
    pub diff_new_side: fn(&str) -> String,
    /// The label text for diff stats.
    pub diff_stats: fn(usize, usize) -> String,
    /// The label text for renamed from.
    pub renamed_from: fn(&str) -> String,
    /// The label text for hidden lines.
    pub hidden_lines: fn(usize) -> String,
    /// The label text for diff mode only.
    pub diff_mode_only: fn(&str, &str) -> String,
    /// The label text for diff truncated.
    pub diff_truncated: fn(usize, Option<usize>) -> String,
    /// The label text for commits ahead.
    pub commits_ahead: fn(usize) -> String,
    /// The label text for token scope.
    pub token_scope: fn(TokenScope) -> String,
    /// The label text for created.
    pub created: fn(&str) -> String,
    /// The label text for expires.
    pub expires: fn(&str) -> String,
    /// The label text for expired.
    pub expired: fn(&str) -> String,
    /// The label text for token actions for.
    pub token_actions_for: fn(&str) -> String,
    /// The label text for revoke token for.
    pub revoke_token_for: fn(&str) -> String,
}

impl Default for Labels {
    fn default() -> Labels {
        Labels {
            // Shared
            loading: "Loading…".into(),
            something_went_wrong: "Something went wrong.".into(),
            action_unavailable: "Action unavailable".into(),
            permission_denied: "Permission denied".into(),
            search_unavailable: "File search unavailable".into(),
            access_denied: "You don’t have permission to view this resource.".into(),
            temporarily_unavailable: "The service is temporarily unavailable. Try again in a moment.".into(),
            missing_resource: "We couldn’t find this item. It may have moved or been deleted.".into(),
            refresh_failed: "Refresh failed".into(),
            search_failed: "Couldn’t search repositories".into(),
            retry_page: "Failed to load. Try again".into(),
            retry_commits: "Failed...try again?".into(),
            create_from_scratch: "Create from scratch".into(),
            import_from_existing: "Import from existing".into(),
            import_existing: "Import existing".into(),
            search_repositories: "Search repositories".into(),
            try_again: "Try again".into(),
            load_more: "Load more".into(),

            // Repository list
            repositories: "Repositories".into(),
            new_repository: "New repository".into(),
            partial_repositories: "Some repositories could not be loaded".into(),
            partial_list_title: "Couldn’t load all repositories".into(),
            partial_list_hint: "Some namespaces didn’t load. Try again to see the full list.".into(),
            partial_search_title: "Search incomplete".into(),
            partial_search_hint: "Some namespaces didn’t load. There may still be matches.".into(),
            load_repositories_failed: "Couldn’t load repositories".into(),
            load_more_repositories_failed: "Couldn’t load more repositories".into(),
            no_repositories: "No repositories yet".into(),
            no_repositories_can_create: "Create one or import an existing Git repository.".into(),
            no_repositories_hint: "Repositories you can access will appear here.".into(),
            no_pushes: "No pushes yet".into(),

            // Create form
            how_to_start: "How to start".into(),
            start_empty: "Empty".into(),
            start_import: "Import".into(),
            source_url: "Source URL".into(),
            source_url_rule: "Use an HTTPS git URL.".into(),
            branch: "Branch".into(),
            branch_placeholder: "The remote's default branch".into(),
            name: "Name".into(),
            name_rule: "Start with a letter or number. Then letters, numbers, dots, hyphens and underscores.".into(),
            description: "Description".into(),
            cancel: "Cancel".into(),
            create_repository: "Create repository".into(),
            import_repository: "Import repository".into(),
            create_failed: "Couldn’t create the repository".into(),
            import_failed: "Couldn’t import the repository".into(),

            // Repository header and actions
            switch_repository: "Switch repository".into(),
            all_repositories: "All repositories".into(),
            repository_crumbs: "Repository".into(),
            back_to_repositories: "Back to repositories".into(),
            fork: "Fork".into(),
            fork_name: "Name for the fork".into(),
            fork_repository: "Fork repository".into(),
            fork_failed: "Couldn’t fork".into(),
            delete: "Delete".into(),
            repository_actions: "Repository actions".into(),
            close: "Close".into(),
            delete_description:
                "This permanently deletes the repository and all its tokens. You can’t undo this action.".into(),
            delete_confirm_label: "Type the full name to confirm".into(),
            keep_repository: "Keep repository".into(),
            delete_repository: "Delete repository".into(),
            delete_failed: "Couldn’t delete".into(),
            show_more: "Show more".into(),
            show_less: "Show less".into(),

            // Clone menu
            clone: "Clone".into(),
            copy_clone_command: "Copy clone command".into(),
            no_remote: "No remote".into(),
            no_remote_description: "This repository has no git remote URL, so there is nothing to clone.".into(),
            git_url: "Git URL".into(),
            token_failed: "Couldn’t mint a token. Try again or copy the URL below.".into(),
            copied: "Copied".into(),

            // Tabs and path bar
            repository_tabs: "Repository".into(),
            files: "Files".into(),
            collapse_file_sidebar: "Collapse file sidebar".into(),
            expand_file_sidebar: "Expand file sidebar".into(),
            commits: "Commits".into(),
            tokens: "Tokens".into(),
            path: "Path".into(),
            parent_folders: "Parent folders".into(),
            find_file: "Find a file".into(),
            branch_or_tag: "Branch or tag".into(),
            branches: "Branches".into(),
            tags: "Tags".into(),
            commit_ref: "Commit".into(),
            find_ref: "Find a branch or tag".into(),
            no_ref_matches: "No matches".into(),
            refs_failed: "Couldn’t load branches and tags.".into(),
            switch_branch: "Switch branch".into(),
            default_branch: "Default".into(),
            recent_files: "Recent".into(),

            // Files
            list_files_failed: "Couldn’t list the files".into(),
            empty_repository: "This repository is empty".into(),
            clone_hint: "Clone this repository to get started.".into(),
            empty_repository_hint: "Use Clone to get its remote and a token, then push your first commit.".into(),
            empty_folder: "This folder is empty".into(),
            submodule: "Submodule".into(),
            symlink: "Symlink".into(),

            // File view
            view: "View".into(),
            preview: "Preview".into(),
            code: "Code".into(),
            copy_failed: "Couldn’t access the clipboard. Copy the text manually.".into(),
            clone_copy_failed: "Couldn’t copy the command. Allow clipboard access and try again.".into(),
            copy_path: "Copy path".into(),
            download: "Download".into(),
            binary_file: "This is a binary file".into(),
            binary_file_hint: "Download it to view the contents.".into(),
            binary_no_download: "It can't be shown here.".into(),
            open_as_plain_text: "Open as plain text".into(),
            large_file_hint: "This file is too large for a highlighted preview. Read it in a new tab or save a copy."
                .into(),
            view_raw: "View raw".into(),
            pdf_too_large: "PDF too large to preview".into(),
            show_anyway: "Show anyway".into(),
            loading_preview: "Loading preview…".into(),
            preview_failed: "This file can't be previewed".into(),
            show_code: "Show code".into(),
            show_preview: "Show preview".into(),
            file_actions: "File actions".into(),
            image: "Image".into(),
            table: "Table".into(),
            no_message: "(no message)".into(),

            // Finder
            find_file_by_name: "Find a file by name".into(),
            cancel_search: "Cancel search".into(),
            read_file_list_failed: "Full file tree unavailable".into(),
            read_mobile_tree_failed: "Full tree unavailable".into(),
            file_list_inline_error: "Couldn’t read the file list.".into(),
            file_notifications: "File notifications".into(),
            dismiss: "Dismiss".into(),
            retrying: "Retrying…".into(),
            search_too_large: "This repository is too large to search by folder. Browse files using the file tree."
                .into(),
            reading_file_list: "Reading the file list…".into(),
            keep_searching: "Keep searching".into(),

            // Commits
            load_commits_failed: "Couldn’t load the history".into(),
            load_more_commits_failed: "Couldn’t load older commits".into(),
            no_commits: "No commits yet".into(),
            no_commits_hint: "Nothing has been pushed to this branch.".into(),
            browse_files: "Browse files".into(),
            agent: "Agent".into(),

            // One commit
            all_commits: "Back".into(),
            load_commit_failed: "Couldn’t load this commit".into(),
            parent_missing: "parent not stored (shallow import)".into(),
            parent: "parent".into(),
            first_commit: "first commit".into(),
            no_files_changed: "This commit changed no files.".into(),
            too_many_files_changed: "Too many changed files to list here".into(),
            changed_files: "Changed files".into(),
            file_status: FileStatusLabels {
                added: "Added".into(),
                modified: "Modified".into(),
                deleted: "Deleted".into(),
                renamed: "Renamed".into(),
            },

            // Diffs
            diff_options: "Diff options".into(),
            diff_layout: "Diff layout".into(),
            diff_unified: "Unified".into(),
            diff_split: "Split".into(),
            line_added: "Added".into(),
            line_removed: "Removed".into(),
            expand_up: "Show 20 lines above".into(),
            expand_down: "Show 20 lines below".into(),
            expand_all: "Show all hidden lines".into(),
            diff_binary: "Binary file not shown.".into(),
            diff_too_large: "This diff is too large to show.".into(),
            diff_rename_only: "File renamed without changes.".into(),
            diff_empty: "No content changes.".into(),
            approximate_diff: "Approximate".into(),
            approximate_diff_note:
                "This change spans too many lines to compare exactly, so it shows as removed and re-added lines.".into(),
            collapse_all_files: "Collapse all".into(),
            expand_all_files: "Expand all".into(),
            load_diff_failed: "Couldn’t load the changes".into(),

            // Compare
            compare: "Compare".into(),
            compare_title: "Compare changes".into(),
            compare_base: "Base".into(),
            compare_head: "Compare".into(),
            compare_failed: "Couldn’t compare these revisions".into(),
            compare_empty: "Nothing to compare".into(),
            compare_empty_hint: "These revisions are identical. Choose a different branch, tag or commit.".into(),
            compare_nothing_hint: "Push commits to a branch, then compare it with another branch, tag or commit."
                .into(),
            compare_files: "Files changed".into(),
            compare_commits: "Commits".into(),
            compare_views: "Changes".into(),

            // Tokens
            load_tokens_failed: "Couldn’t load tokens".into(),
            no_tokens: "No tokens yet".into(),
            no_tokens_hint: "Tokens appear here when someone uses Clone.".into(),
            token_state: TokenStateLabels {
                active: "Active".into(),
                expired: "Expired".into(),
                revoked: "Revoked".into(),
            },
            revoke: "Revoke".into(),
            token_actions: "Token actions".into(),
            revoke_token_title: "Revoke token?".into(),
            revoke_token_hint: "Anyone using this token will lose access immediately.".into(),
            revoke_token: "Revoke token".into(),
            keep: "Keep".into(),
            revoke_failed: "Couldn’t revoke the token".into(),
            // Formatters
            match_count: |shown: usize, total: usize| {
                format!("{shown} of {total}{}", if total == 1 { " match" } else { " matches" })
            },
            time_ago: |ms: i64| util::time_ago_ms(ms, util::now_millis()),
            no_repository_matches: |query: &str| format!("No repositories match “{query}”"),
            pushed: |ago: &str| format!("Pushed {ago}"),
            open_failed: |repo: &str| format!("Couldn’t open {repo}"),
            fork_title: |repo: &str| format!("Fork {repo}"),
            copy_to_clipboard: |name: &str| format!("Copy {name} to clipboard"),
            delete_label: |repo: &str| format!("Delete {repo}"),
            clone_title: |repo: &str| format!("Clone {repo}"),
            clone_description: |scope: TokenScope| match scope {
                TokenScope::Write => "Copying creates a temporary read\u{2011}write token for this repository.".into(),
                TokenScope::Read => "Copying creates a temporary read\u{2011}only token for this repository.".into(),
            },
            copy_row: |name: &str| format!("Copy {name}"),
            copied_until: |time: &str| format!("Copied · works until {time}"),
            ref_button: |git_ref: &str| format!("Branch or tag: {git_ref}"),
            files_button: |path: &str| format!("Files: {path}"),
            file_sheet_description: |git_ref: &str, count: usize| {
                format!("{git_ref} · {} file{}", format_count(count), if count == 1 { "" } else { "s" })
            },
            open_folder_failed: |path: &str| format!("Couldn’t open {path}"),
            open_file_failed: |name: &str| format!("Couldn’t open {name}"),
            lines: |count: usize| format!("{} line{}", format_count(count), if count == 1 { "" } else { "s" }),
            contents_of: |name: &str| format!("Contents of {name}"),
            showing_rows: |shown: usize, total: usize| {
                format!("Showing the first {} of {} rows", format_count(shown), format_count(total))
            },
            json_entries: |count: usize, list: bool| {
                let noun = if list {
                    if count == 1 { "item" } else { "items" }
                } else if count == 1 {
                    "key"
                } else {
                    "keys"
                };
                format!("{} {noun}", format_count(count))
            },
            showing_json_entries: |shown: usize, total: usize, list: bool| {
                format!(
                    "Showing the first {} of {} {}",
                    format_count(shown),
                    format_count(total),
                    if list { "items" } else { "keys" }
                )
            },
            hidden_entries: |count: usize| format!("{} entries hidden across groups", format_count(count)),
            more_json_entries: |count: usize| format!("{} more", format_count(count)),
            showing_lines: |shown: usize, total: usize| {
                format!("Showing the first {} of {} lines.", format_count(shown), format_count(total))
            },
            show_all_lines: |count: usize| format!("Show all {} lines", format_count(count)),
            pdf_limit: |limit: u64, size: Option<&str>| match size {
                Some(size) => format!("This PDF is {size}. The limit is {limit} MB."),
                None => format!("This PDF exceeds the {limit} MB preview limit."),
            },
            too_large_to_preview: |size: &str| format!("This file is too large to preview ({size})."),
            readme_failed: |name: &str| format!("Couldn’t load {name}"),
            reveal_in_tree: |path: &str| format!("Reveal {path} in file tree"),
            file_count: |count: usize| {
                format!("{count} file{}. Type part of a name.", if count == 1 { "" } else { "s" })
            },
            no_file_matches: |query: &str| format!("No file matches “{query}”"),
            no_match_in_folders: |count: usize| {
                format!(
                    "No match in the {} {} read so far",
                    format_count(count),
                    if count == 1 { "folder" } else { "folders" }
                )
            },
            committed: |ago: &str| format!("committed {ago}"),
            browse_files_at: |hash: &str| format!("Browse files at {hash}"),
            files_changed: |count: usize| {
                format!("{} file{} changed", format_count(count), if count == 1 { "" } else { "s" })
            },
            files_changed_at_least: |count: usize| format!("{}+ files changed", format_count(count)),
            changes_to: |name: &str| format!("Changes to {name}"),
            diff_old_side: |name: &str| format!("{name} before"),
            diff_new_side: |name: &str| format!("{name} after"),
            diff_stats: |additions: usize, deletions: usize| {
                format!(
                    "{} addition{}, {} deletion{}",
                    format_count(additions),
                    if additions == 1 { "" } else { "s" },
                    format_count(deletions),
                    if deletions == 1 { "" } else { "s" }
                )
            },
            renamed_from: |path: &str| format!("Renamed from {path}"),
            hidden_lines: |count: usize| {
                format!("{} hidden line{}", format_count(count), if count == 1 { "" } else { "s" })
            },
            diff_mode_only: |from: &str, to: &str| format!("File mode changed from {from} to {to}."),
            diff_truncated: |shown: usize, omitted: Option<usize>| match omitted {
                Some(omitted) if omitted != 0 => format!(
                    "Showing {} changed files. {} more were left out.",
                    format_count(shown),
                    format_count(omitted)
                ),
                _ => format!("Showing the first {} changed files. More were left out.", format_count(shown)),
            },
            commits_ahead: |count: usize| {
                format!("{} commit{}", format_count(count), if count == 1 { "" } else { "s" })
            },
            token_scope: |scope: TokenScope| match scope {
                TokenScope::Write => "Read-write".into(),
                TokenScope::Read => "Read-only".into(),
            },
            created: |ago: &str| format!("Created {ago}"),
            expires: |date: &str| format!("Expires {date}"),
            expired: |ago: &str| format!("Expired {ago}"),
            token_actions_for: |id: &str| format!("Actions for token {id}"),
            revoke_token_for: |id: &str| format!("Revoke token {id}"),
        }
    }
}

impl Labels {
    /// Configures the match count of the Labels.
    pub fn match_count(&self, shown: usize, total: usize) -> String {
        (self.match_count)(shown, total)
    }

    /// Configures the time ago of the Labels.
    pub fn time_ago(&self, ms: i64) -> String {
        (self.time_ago)(ms)
    }

    /// Configures the no repository matches of the Labels.
    pub fn no_repository_matches(&self, query: &str) -> String {
        (self.no_repository_matches)(query)
    }

    /// Configures the pushed of the Labels.
    pub fn pushed(&self, ago: &str) -> String {
        (self.pushed)(ago)
    }

    /// Configures the open failed of the Labels.
    pub fn open_failed(&self, repo: &str) -> String {
        (self.open_failed)(repo)
    }

    /// Configures the fork title of the Labels.
    pub fn fork_title(&self, repo: &str) -> String {
        (self.fork_title)(repo)
    }

    /// Configures the copy to clipboard of the Labels.
    pub fn copy_to_clipboard(&self, name: &str) -> String {
        (self.copy_to_clipboard)(name)
    }

    /// Configures the delete label of the Labels.
    pub fn delete_label(&self, repo: &str) -> String {
        (self.delete_label)(repo)
    }

    /// Configures the clone title of the Labels.
    pub fn clone_title(&self, repo: &str) -> String {
        (self.clone_title)(repo)
    }

    /// Configures the clone description of the Labels.
    pub fn clone_description(&self, scope: TokenScope) -> String {
        (self.clone_description)(scope)
    }

    /// Configures the copy row of the Labels.
    pub fn copy_row(&self, name: &str) -> String {
        (self.copy_row)(name)
    }

    /// Configures the copied until of the Labels.
    pub fn copied_until(&self, time: &str) -> String {
        (self.copied_until)(time)
    }

    /// Configures the ref button of the Labels.
    pub fn ref_button(&self, git_ref: &str) -> String {
        (self.ref_button)(git_ref)
    }

    /// Configures the files button of the Labels.
    pub fn files_button(&self, path: &str) -> String {
        (self.files_button)(path)
    }

    /// Configures the file sheet description of the Labels.
    pub fn file_sheet_description(&self, git_ref: &str, count: usize) -> String {
        (self.file_sheet_description)(git_ref, count)
    }

    /// Configures the open folder failed of the Labels.
    pub fn open_folder_failed(&self, path: &str) -> String {
        (self.open_folder_failed)(path)
    }

    /// Configures the open file failed of the Labels.
    pub fn open_file_failed(&self, name: &str) -> String {
        (self.open_file_failed)(name)
    }

    /// Configures the lines of the Labels.
    pub fn lines(&self, count: usize) -> String {
        (self.lines)(count)
    }

    /// Configures the contents of of the Labels.
    pub fn contents_of(&self, name: &str) -> String {
        (self.contents_of)(name)
    }

    /// Configures the showing rows of the Labels.
    pub fn showing_rows(&self, shown: usize, total: usize) -> String {
        (self.showing_rows)(shown, total)
    }

    /// Configures the JSON entries of the Labels.
    pub fn json_entries(&self, count: usize, list: bool) -> String {
        (self.json_entries)(count, list)
    }

    /// Configures the showing JSON entries of the Labels.
    pub fn showing_json_entries(&self, shown: usize, total: usize, list: bool) -> String {
        (self.showing_json_entries)(shown, total, list)
    }

    /// Configures the hidden entries of the Labels.
    pub fn hidden_entries(&self, count: usize) -> String {
        (self.hidden_entries)(count)
    }

    /// Configures the more JSON entries of the Labels.
    pub fn more_json_entries(&self, count: usize) -> String {
        (self.more_json_entries)(count)
    }

    /// Configures the showing lines of the Labels.
    pub fn showing_lines(&self, shown: usize, total: usize) -> String {
        (self.showing_lines)(shown, total)
    }

    /// Sets whether the Labels shows its all lines.
    pub fn show_all_lines(&self, count: usize) -> String {
        (self.show_all_lines)(count)
    }

    /// Configures the PDF limit of the Labels.
    pub fn pdf_limit(&self, limit: u64, size: Option<&str>) -> String {
        (self.pdf_limit)(limit, size)
    }

    /// Configures the too large to preview of the Labels.
    pub fn too_large_to_preview(&self, size: &str) -> String {
        (self.too_large_to_preview)(size)
    }

    /// Configures the readme failed of the Labels.
    pub fn readme_failed(&self, name: &str) -> String {
        (self.readme_failed)(name)
    }

    /// Configures the reveal in tree of the Labels.
    pub fn reveal_in_tree(&self, path: &str) -> String {
        (self.reveal_in_tree)(path)
    }

    /// Configures the file count of the Labels.
    pub fn file_count(&self, count: usize) -> String {
        (self.file_count)(count)
    }

    /// Configures the no file matches of the Labels.
    pub fn no_file_matches(&self, query: &str) -> String {
        (self.no_file_matches)(query)
    }

    /// Configures the no match in folders of the Labels.
    pub fn no_match_in_folders(&self, count: usize) -> String {
        (self.no_match_in_folders)(count)
    }

    /// Configures the committed of the Labels.
    pub fn committed(&self, ago: &str) -> String {
        (self.committed)(ago)
    }

    /// Configures the browse files at of the Labels.
    pub fn browse_files_at(&self, hash: &str) -> String {
        (self.browse_files_at)(hash)
    }

    /// Configures the files changed of the Labels.
    pub fn files_changed(&self, count: usize) -> String {
        (self.files_changed)(count)
    }

    /// Configures the files changed at least of the Labels.
    pub fn files_changed_at_least(&self, count: usize) -> String {
        (self.files_changed_at_least)(count)
    }

    /// Configures the changes to of the Labels.
    pub fn changes_to(&self, name: &str) -> String {
        (self.changes_to)(name)
    }

    /// Configures the diff old side of the Labels.
    pub fn diff_old_side(&self, name: &str) -> String {
        (self.diff_old_side)(name)
    }

    /// Configures the diff new side of the Labels.
    pub fn diff_new_side(&self, name: &str) -> String {
        (self.diff_new_side)(name)
    }

    /// Configures the diff stats of the Labels.
    pub fn diff_stats(&self, additions: usize, deletions: usize) -> String {
        (self.diff_stats)(additions, deletions)
    }

    /// Configures the renamed from of the Labels.
    pub fn renamed_from(&self, path: &str) -> String {
        (self.renamed_from)(path)
    }

    /// Configures the hidden lines of the Labels.
    pub fn hidden_lines(&self, count: usize) -> String {
        (self.hidden_lines)(count)
    }

    /// Configures the diff mode only of the Labels.
    pub fn diff_mode_only(&self, from: &str, to: &str) -> String {
        (self.diff_mode_only)(from, to)
    }

    /// Configures the diff truncated of the Labels.
    pub fn diff_truncated(&self, shown: usize, omitted: Option<usize>) -> String {
        (self.diff_truncated)(shown, omitted)
    }

    /// Configures the commits ahead of the Labels.
    pub fn commits_ahead(&self, count: usize) -> String {
        (self.commits_ahead)(count)
    }

    /// Configures the token scope of the Labels.
    pub fn token_scope(&self, scope: TokenScope) -> String {
        (self.token_scope)(scope)
    }

    /// Configures the created of the Labels.
    pub fn created(&self, ago: &str) -> String {
        (self.created)(ago)
    }

    /// Configures the expires of the Labels.
    pub fn expires(&self, date: &str) -> String {
        (self.expires)(date)
    }

    /// Configures the expired of the Labels.
    pub fn expired(&self, ago: &str) -> String {
        (self.expired)(ago)
    }

    /// Configures the token actions for of the Labels.
    pub fn token_actions_for(&self, id: &str) -> String {
        (self.token_actions_for)(id)
    }

    /// Configures the revoke token for of the Labels.
    pub fn revoke_token_for(&self, id: &str) -> String {
        (self.revoke_token_for)(id)
    }
}

/// Formats a count with `,` between thousands, as `en-US` does.
fn format_count(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, character) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(character);
    }
    out
}
