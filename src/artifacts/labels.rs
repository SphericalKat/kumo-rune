//! The default copy and label lookups.

use super::types::TokenScope;
use super::util;

/// The copy for the changed-file status badges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStatusLabels {
    pub added: String,
    pub modified: String,
    pub deleted: String,
    pub renamed: String,
}

/// The copy for the token state badges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenStateLabels {
    pub active: String,
    pub expired: String,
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
    /// The loading text shown in loading states and buttons.
    pub loading: String,
    /// The fallback error title or message when no specific reason is known.
    pub something_went_wrong: String,
    /// The title when the create form selects a mode the options do not allow.
    pub action_unavailable: String,
    /// The title of an access-denied error.
    pub permission_denied: String,
    /// The title of a `SEARCH_LIMIT` error.
    pub search_unavailable: String,
    /// The description of an access-denied error.
    pub access_denied: String,
    /// The description of any error not covered by a more specific label.
    pub temporarily_unavailable: String,
    /// The description of a `NOT_FOUND` error.
    pub missing_resource: String,
    /// The title of a banner when refreshing existing data fails.
    pub refresh_failed: String,
    /// The error title when a repository search fails.
    pub search_failed: String,
    /// The retry button label when a later page of a list fails.
    pub retry_page: String,
    /// The retry button label when loading older commits fails.
    pub retry_commits: String,
    /// The new-repository menu item for an empty repository.
    pub create_from_scratch: String,
    /// The new-repository menu item for importing an existing repository.
    pub import_from_existing: String,
    /// The button that starts an import from the empty repository list.
    pub import_existing: String,
    /// The placeholder and label of the repository search field.
    pub search_repositories: String,
    /// The retry button label in error states, banners and retry rows.
    pub try_again: String,
    /// The button label when a list has another page to load.
    pub load_more: String,

    // Repository list
    /// The heading of the repository list and its breadcrumb button.
    pub repositories: String,
    /// The button or menu title that starts a new repository.
    pub new_repository: String,
    /// The banner shown when some repositories failed to load.
    pub partial_repositories: String,
    /// The title when the repository list is partial and empty.
    pub partial_list_title: String,
    /// The description under `partial_list_title`.
    pub partial_list_hint: String,
    /// The title when a repository search is partial and empty.
    pub partial_search_title: String,
    /// The description under `partial_search_title`.
    pub partial_search_hint: String,
    /// The error title when repositories fail to load.
    pub load_repositories_failed: String,
    /// The screen reader label when the next page of repositories fails.
    pub load_more_repositories_failed: String,
    /// The title of the empty repository list.
    pub no_repositories: String,
    /// The description of the empty list when the viewer can both create and import repositories.
    pub no_repositories_can_create: String,
    /// The description of the empty list when the viewer cannot create or import repositories.
    pub no_repositories_hint: String,
    /// The text in place of a push time when the repository has no pushes.
    pub no_pushes: String,

    // Create form
    /// The label of the import source URL field.
    pub source_url: String,
    /// The error under the source URL field when it is not an HTTPS git URL.
    pub source_url_rule: String,
    /// The label of the optional branch field for imports.
    pub branch: String,
    /// The placeholder in the branch field.
    pub branch_placeholder: String,
    /// The label of the repository name field.
    pub name: String,
    /// The error shown when the repository or fork name is invalid.
    pub name_rule: String,
    /// The label of the description field.
    pub description: String,
    /// The dismiss button label of dialogs.
    pub cancel: String,
    /// The title and submit button label for a new empty repository.
    pub create_repository: String,
    /// The title and submit button label for an imported repository.
    pub import_repository: String,
    /// The error title when creating a repository fails.
    pub create_failed: String,
    /// The error title when importing a repository fails.
    pub import_failed: String,

    // Repository header and actions
    /// The accessible label of the repository switcher button.
    pub switch_repository: String,
    /// The repository switcher item that opens the repository list.
    pub all_repositories: String,
    pub repository_crumbs: String,
    /// The button label that returns to the repository list.
    pub back_to_repositories: String,
    /// The label of the actions that fork the repository.
    pub fork: String,
    /// The label of the fork name field.
    pub fork_name: String,
    /// The submit button label of the fork dialog.
    pub fork_repository: String,
    /// The banner title when forking fails.
    pub fork_failed: String,
    /// The menu item label that opens the delete repository dialog.
    pub delete: String,
    /// The accessible label of the repository actions button and menu.
    pub repository_actions: String,
    /// The accessible label of dialog and sheet close buttons.
    pub close: String,
    /// The warning text in the delete repository dialog.
    pub delete_description: String,
    /// The label of the field where the reader types the repository name to confirm deletion.
    pub delete_confirm_label: String,
    /// The submit button label in the delete repository dialog.
    pub delete_repository: String,
    /// The banner title when deleting the repository fails.
    pub delete_failed: String,
    /// The button in the file finder that shows more matches.
    pub show_more: String,
    pub show_less: String,

    // Clone menu
    /// The Clone button and sheet action label.
    pub clone: String,
    /// The button that copies the git clone command.
    pub copy_clone_command: String,
    /// The title when the repository has no remote to clone.
    pub no_remote: String,
    /// The description under `no_remote`.
    pub no_remote_description: String,
    /// The heading above the clone URL.
    pub git_url: String,
    /// The error shown when minting a clone token fails.
    pub token_failed: String,
    /// The label shown after copying a file path.
    pub copied: String,

    // Tabs and path bar
    /// The accessible label of the repository tab bar.
    pub repository_tabs: String,
    pub files: String,
    /// The accessible label of the button that hides the file sidebar.
    pub collapse_file_sidebar: String,
    /// The accessible label of the button that shows the file sidebar.
    pub expand_file_sidebar: String,
    pub commits: String,
    pub tokens: String,
    /// The accessible label of the breadcrumb trail.
    pub path: String,
    /// The accessible label of the parent folders menu.
    pub parent_folders: String,
    /// The placeholder of the file filter field in the tree.
    pub find_file: String,
    /// The fallback label of the branch and tag switcher.
    pub branch_or_tag: String,
    /// The heading of the branches group in the branch and tag picker.
    pub branches: String,
    /// The heading of the tags group in the branch and tag picker.
    pub tags: String,
    /// The heading of the current-commit group in the branch and tag picker.
    pub commit_ref: String,
    /// The placeholder and label of the search field in the branch and tag picker.
    pub find_ref: String,
    /// The text when the branch and tag picker has no matches.
    pub no_ref_matches: String,
    /// The error title when branches and tags fail to load.
    pub refs_failed: String,
    /// The title of the branch and tag sheet.
    pub switch_branch: String,
    /// The hint beside the default branch in the picker.
    pub default_branch: String,
    /// The heading of the recent files group in the file finder.
    pub recent_files: String,

    // Files
    /// The error title when the file list fails to load.
    pub list_files_failed: String,
    /// The title of an empty repository's file tab.
    pub empty_repository: String,
    /// The description under `empty_repository` when Clone can mint only read tokens.
    pub clone_hint: String,
    /// The description under `empty_repository` when Clone can mint read-write tokens.
    pub empty_repository_hint: String,
    /// The title shown in a folder with no entries.
    pub empty_folder: String,
    /// The badge label for a submodule entry.
    pub submodule: String,
    /// The badge label for a symlink entry.
    pub symlink: String,

    // File view
    pub view: String,
    /// The Preview tab label and the accessible label of a preview region.
    pub preview: String,
    /// The Code tab label and the accessible label of a code block.
    pub code: String,
    pub copy_failed: String,
    pub clone_copy_failed: String,
    /// The label of the button that copies the file path.
    pub copy_path: String,
    /// The button label that downloads the file.
    pub download: String,
    /// The title of the empty state for a binary file.
    pub binary_file: String,
    /// The description under `binary_file` when the file can be downloaded.
    pub binary_file_hint: String,
    /// The description under `binary_file` when the file cannot be downloaded.
    pub binary_no_download: String,
    /// The title shown for a file too large for a highlighted preview.
    pub open_as_plain_text: String,
    /// The description under `open_as_plain_text`.
    pub large_file_hint: String,
    /// The button label for opening the raw file in a new tab.
    pub view_raw: String,
    pub pdf_too_large: String,
    /// The button that previews a file over its preview size limit anyway.
    pub show_anyway: String,
    /// The label shown while a preview loads.
    pub loading_preview: String,
    /// The name of the play button of an audio or video player.
    pub media_play: String,
    /// The name of the pause button of an audio or video player.
    pub media_pause: String,
    /// The name of the button that mutes an audio or video player.
    pub media_mute: String,
    /// The name of the button that unmutes an audio or video player.
    pub media_unmute: String,
    /// The name of the position rail of an audio player.
    pub media_scrubber_audio: String,
    /// The name of the position rail of a video player.
    pub media_scrubber_video: String,
    /// The name of the volume slider of an audio or video player.
    pub media_volume: String,
    /// The name of the button that opens the more menu of a player.
    pub media_more: String,
    /// The label of the playback speed group in the more menu.
    pub media_playback_speed: String,
    /// The speed of 1 in the more menu.
    pub media_speed_normal: String,
    /// The more menu item that opens the picture in picture window.
    pub media_picture_in_picture: String,
    /// The more menu item that makes a video fill the window.
    pub media_full_screen: String,
    /// The more menu item that leaves full screen.
    pub media_exit_full_screen: String,
    /// The title when a preview cannot be shown.
    pub preview_failed: String,
    /// The button that switches from a preview to the file's code.
    pub show_code: String,
    /// The button that switches from code to the file's preview.
    pub show_preview: String,
    /// The accessible label of the file actions menu.
    pub file_actions: String,
    /// The visible text for Markdown images without alt text.
    pub image: String,
    /// The accessible label of a Markdown table.
    pub table: String,
    /// The commit subject shown when the commit message is empty.
    pub no_message: String,

    // Finder
    /// The label and placeholder of the file name search field.
    pub find_file_by_name: String,
    /// The accessible label of the button that closes the file search.
    pub cancel_search: String,
    /// The error title when the full file list is unavailable.
    pub read_file_list_failed: String,
    /// The inline error text inside the file list retry row.
    pub file_list_inline_error: String,
    /// The accessible label of the toast region inside the file tree.
    pub file_notifications: String,
    /// The button label that dismisses a file error toast.
    pub dismiss: String,
    /// The retry button label while a retry is pending.
    pub retrying: String,
    /// The description of a `SEARCH_LIMIT` error.
    pub search_too_large: String,
    /// The loading label while file paths are read.
    pub reading_file_list: String,
    /// The button label that keeps reading folders during a search.
    pub keep_searching: String,

    // Commits
    /// The error title when the commit history fails to load.
    pub load_commits_failed: String,
    /// The screen reader label when the next page of commits fails.
    pub load_more_commits_failed: String,
    /// The title of the empty commit history.
    pub no_commits: String,
    /// The description under `no_commits`.
    pub no_commits_hint: String,
    /// The button label that opens the files tab at a commit.
    pub browse_files: String,
    /// The text beside an author's name when they are an agent.
    pub agent: String,

    // One commit
    /// The back link label on a commit detail page. Default "Back".
    pub all_commits: String,
    /// The error title when the commit detail fails to load.
    pub load_commit_failed: String,
    /// The hint shown when the parent commit is not stored (a shallow import).
    pub parent_missing: String,
    /// The word before the parent commit hash.
    pub parent: String,
    /// The hint shown when a commit has no parent.
    pub first_commit: String,
    /// The text shown when a commit changed no files.
    pub no_files_changed: String,
    /// The title shown when the changed-file list is too long to enumerate.
    pub too_many_files_changed: String,
    /// The accessible label of changed-file lists and the changed-files tree.
    pub changed_files: String,
    /// The badges for each change status.
    pub file_status: FileStatusLabels,

    // Diffs
    /// The accessible label of the diff options button and menu.
    pub diff_options: String,
    /// The menu item that selects the unified diff layout.
    pub diff_unified: String,
    /// The menu item that selects the split diff layout.
    pub diff_split: String,
    pub line_added: String,
    pub line_removed: String,
    /// The label and tooltip of the gap button that shows 20 more hidden lines above.
    pub expand_up: String,
    /// The label and tooltip of the gap button that shows 20 more hidden lines below.
    pub expand_down: String,
    /// The label and tooltip of the gap button that shows all hidden lines.
    pub expand_all: String,
    /// The notice shown in place of a binary file's diff.
    pub diff_binary: String,
    /// The notice shown in place of a diff that is too large.
    pub diff_too_large: String,
    /// The notice shown for a renamed file with no content changes.
    pub diff_rename_only: String,
    /// The notice shown when a file has no content changes.
    pub diff_empty: String,
    /// The text beside ≈ in an approximate diff badge.
    pub approximate_diff: String,
    /// The note under a diff that fell back to a coarse delete and insert hunk.
    pub approximate_diff_note: String,
    /// The options menu item that collapses every changed file.
    pub collapse_all_files: String,
    /// The options menu item that expands every changed file.
    pub expand_all_files: String,
    /// The error title when a commit's diff fails to load.
    pub load_diff_failed: String,

    // Compare
    pub compare: String,
    /// The accessible label of the base revision picker.
    pub compare_base: String,
    /// The accessible label of the head revision picker.
    pub compare_head: String,
    /// The error title when the comparison fails to load.
    pub compare_failed: String,
    /// The title of the empty comparison state.
    pub compare_empty: String,
    /// The description when both sides are the same revision or have no changes.
    pub compare_empty_hint: String,
    /// The description when there are no commits to compare.
    pub compare_nothing_hint: String,
    /// The tab label for the changed files list.
    pub compare_files: String,
    /// The tab label for the commit list.
    pub compare_commits: String,
    /// The accessible label of the compare tabs.
    pub compare_views: String,

    // Tokens
    /// The error title when the token list fails to load.
    pub load_tokens_failed: String,
    /// The title of the empty token list.
    pub no_tokens: String,
    /// The description under `no_tokens`.
    pub no_tokens_hint: String,
    /// The badges for each token state.
    pub token_state: TokenStateLabels,
    /// The button label that starts revoking a token.
    pub revoke: String,
    /// The title of the token actions sheet.
    pub token_actions: String,
    /// The title of the token sheet while revoke confirmation is shown.
    pub revoke_token_title: String,
    /// The warning shown while confirming a revoke.
    pub revoke_token_hint: String,
    /// The action label that confirms revoking the token.
    pub revoke_token: String,
    /// The button and dismiss label that cancels a revoke confirmation.
    pub keep: String,
    /// The error title when revoking the token fails.
    pub revoke_failed: String,

    // Formatters
    /// Formats the file finder match count. `shown` is the number of matches displayed and `total` the number found.
    pub match_count: fn(usize, usize) -> String,
    /// Formats a timestamp in milliseconds since the Unix epoch as relative time for repositories, commits and tokens.
    pub time_ago: fn(i64) -> String,
    /// Formats the empty repository list message when a search has no match. `query` is the search text.
    pub no_repository_matches: fn(&str) -> String,
    /// Formats the push time beside a repository row. `ago` is the output of `time_ago`.
    pub pushed: fn(&str) -> String,
    /// Formats the error title when opening a repository fails. `repo` is the repository name.
    pub open_failed: fn(&str) -> String,
    /// Formats the fork dialog title. `repo` is the source repository name.
    pub fork_title: fn(&str) -> String,
    /// Formats the accessible label of the button that copies the repository name. `name` is the repository name.
    pub copy_to_clipboard: fn(&str) -> String,
    /// Formats the accessible label of the delete button. `repo` is the repository name.
    pub delete_label: fn(&str) -> String,
    /// Formats the clone popover and sheet title, and the popover's accessible label. `repo` is the repository name.
    pub clone_title: fn(&str) -> String,
    /// Formats the clone description for the token `scope` that Clone will mint.
    pub clone_description: fn(TokenScope) -> String,
    /// Formats the accessible label of a copy button. `name` is the row heading, such as the Git URL label.
    pub copy_row: fn(&str) -> String,
    /// Formats the confirmation after copying a clone command. `time` is when the minted token expires.
    pub copied_until: fn(&str) -> String,
    /// Formats the accessible label of the branch and tag switcher. `git_ref` is the picker's accessible name.
    pub ref_button: fn(&str) -> String,
    /// Formats the accessible label of the file sheet trigger. `path` is the open file or folder path, or the
    /// repository name at the root.
    pub files_button: fn(&str) -> String,
    /// Formats the description of the file sheet dialog. `git_ref` is the current ref and `count` the number of paths.
    pub file_sheet_description: fn(&str, usize) -> String,
    /// Formats the error title when a folder fails to open. `path` is the folder path.
    pub open_folder_failed: fn(&str) -> String,
    /// Formats the error title when a file fails to open. `name` is the file name.
    pub open_file_failed: fn(&str) -> String,
    /// Formats a line count beside a file size. `count` is the number of lines.
    pub lines: fn(usize) -> String,
    /// Formats the accessible region label around the open file's contents. `name` is the file name.
    pub contents_of: fn(&str) -> String,
    /// Formats the table preview footer when rows are cut off. `shown` is the rows shown and `total` the row count.
    pub showing_rows: fn(usize, usize) -> String,
    /// Formats the entry count in a JSON node header. `count` is the entry count and `list` is true for an array.
    pub json_entries: fn(usize, bool) -> String,
    /// Formats the JSON footer when one group is cut off. `shown` is the entries shown, `total` the group
    /// size and `list` is true for an array.
    pub showing_json_entries: fn(usize, usize, bool) -> String,
    /// Formats the JSON footer when several groups are cut off. `count` is the number of hidden entries.
    pub hidden_entries: fn(usize) -> String,
    /// Formats the "more" line inside an expanded JSON node. `count` is the number of entries not shown.
    pub more_json_entries: fn(usize) -> String,
    /// Formats the code footer when a long file is cut off. `shown` is the lines shown and `total` the line count.
    pub showing_lines: fn(usize, usize) -> String,
    /// Formats the button that shows every line of a cut-off file. `count` is the total line count.
    pub show_all_lines: fn(usize) -> String,
    /// Formats the PDF size warning. `limit` is the preview limit in MB and `size` is the formatted file size
    /// when known.
    pub pdf_limit: fn(u64, Option<&str>) -> String,
    /// Formats the title when a preview exceeds its size limit. `size` is the formatted file size.
    pub too_large_to_preview: fn(&str) -> String,
    /// Formats the error title when a README fails to load. `name` is the README file name.
    pub readme_failed: fn(&str) -> String,
    /// Formats the tooltip and accessible label of the button that reveals a file in the tree. `path` is the file path.
    pub reveal_in_tree: fn(&str) -> String,
    /// Formats the file finder hint shown when the file list is complete and the query is empty. `count` is
    /// the number of files.
    pub file_count: fn(usize) -> String,
    /// Formats the message when a file search has no matches. `query` is the trimmed search text.
    pub no_file_matches: fn(&str) -> String,
    /// Formats the message when a folder walk found no match. `count` is the number of folders read so far.
    pub no_match_in_folders: fn(usize) -> String,
    /// Formats the date line on a commit detail. `ago` is the output of `time_ago`.
    pub committed: fn(&str) -> String,
    /// Formats the button label that browses files at a commit. `hash` is the short commit hash.
    pub browse_files_at: fn(&str) -> String,
    /// Formats the changed file count in diff toolbars and commit details. `count` is the number of changed files.
    pub files_changed: fn(usize) -> String,
    /// Formats the file count when more files were left out. `count` is the number of files known.
    pub files_changed_at_least: fn(usize) -> String,
    /// Formats the accessible label of the region showing one file's diff. `name` is the file name.
    pub changes_to: fn(&str) -> String,
    /// Formats the accessible label of the old side of a split diff. `name` is the file name.
    pub diff_old_side: fn(&str) -> String,
    /// Formats the accessible label of the new side of a split diff. `name` is the file name.
    pub diff_new_side: fn(&str) -> String,
    /// Formats the accessible label of the added and deleted line counts. `additions` and `deletions` are line counts.
    pub diff_stats: fn(usize, usize) -> String,
    /// Formats a renamed file's previous path. `path` is the old path.
    pub renamed_from: fn(&str) -> String,
    /// Formats the number of hidden lines in a gap row. `count` is the hidden line count.
    pub hidden_lines: fn(usize) -> String,
    /// Formats the notice when only the file mode changed. `from` and `to` are the old and new git modes.
    pub diff_mode_only: fn(&str, &str) -> String,
    /// Formats the notice when the file list is cut off. `shown` is the files listed and `omitted` the files
    /// left out, when known.
    pub diff_truncated: fn(usize, Option<usize>) -> String,
    /// Formats the accessible label of a compare commit list. `count` is the number of commits ahead.
    pub commits_ahead: fn(usize) -> String,
    /// Formats a token's scope, such as "Read-only".
    pub token_scope: fn(TokenScope) -> String,
    /// Formats when a token was created. `ago` is relative time in rows or a formatted date in details.
    pub created: fn(&str) -> String,
    /// Formats when a token expires. `date` is a formatted date.
    pub expires: fn(&str) -> String,
    /// Formats when a token expired. `ago` is relative time from `time_ago`.
    pub expired: fn(&str) -> String,
    /// Formats the accessible label of a token's actions button. `id` is the token ID.
    pub token_actions_for: fn(&str) -> String,
    /// Formats the accessible label of the button that revokes a token. `id` is the token ID.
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
            media_play: "play".into(),
            media_pause: "pause".into(),
            media_mute: "mute".into(),
            media_unmute: "unmute".into(),
            media_scrubber_audio: "audio time scrubber".into(),
            media_scrubber_video: "video time scrubber".into(),
            media_volume: "volume".into(),
            media_more: "show more media controls".into(),
            media_playback_speed: "Playback speed".into(),
            media_speed_normal: "Normal".into(),
            media_picture_in_picture: "Picture-in-Picture".into(),
            media_full_screen: "Full screen".into(),
            media_exit_full_screen: "Exit full screen".into(),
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
    pub fn match_count(&self, shown: usize, total: usize) -> String {
        (self.match_count)(shown, total)
    }

    pub fn time_ago(&self, ms: i64) -> String {
        (self.time_ago)(ms)
    }

    pub fn no_repository_matches(&self, query: &str) -> String {
        (self.no_repository_matches)(query)
    }

    pub fn pushed(&self, ago: &str) -> String {
        (self.pushed)(ago)
    }

    pub fn open_failed(&self, repo: &str) -> String {
        (self.open_failed)(repo)
    }

    pub fn fork_title(&self, repo: &str) -> String {
        (self.fork_title)(repo)
    }

    pub fn copy_to_clipboard(&self, name: &str) -> String {
        (self.copy_to_clipboard)(name)
    }

    pub fn delete_label(&self, repo: &str) -> String {
        (self.delete_label)(repo)
    }

    pub fn clone_title(&self, repo: &str) -> String {
        (self.clone_title)(repo)
    }

    pub fn clone_description(&self, scope: TokenScope) -> String {
        (self.clone_description)(scope)
    }

    pub fn copy_row(&self, name: &str) -> String {
        (self.copy_row)(name)
    }

    pub fn copied_until(&self, time: &str) -> String {
        (self.copied_until)(time)
    }

    pub fn ref_button(&self, git_ref: &str) -> String {
        (self.ref_button)(git_ref)
    }

    pub fn files_button(&self, path: &str) -> String {
        (self.files_button)(path)
    }

    pub fn file_sheet_description(&self, git_ref: &str, count: usize) -> String {
        (self.file_sheet_description)(git_ref, count)
    }

    pub fn open_folder_failed(&self, path: &str) -> String {
        (self.open_folder_failed)(path)
    }

    pub fn open_file_failed(&self, name: &str) -> String {
        (self.open_file_failed)(name)
    }

    pub fn lines(&self, count: usize) -> String {
        (self.lines)(count)
    }

    pub fn contents_of(&self, name: &str) -> String {
        (self.contents_of)(name)
    }

    pub fn showing_rows(&self, shown: usize, total: usize) -> String {
        (self.showing_rows)(shown, total)
    }

    pub fn json_entries(&self, count: usize, list: bool) -> String {
        (self.json_entries)(count, list)
    }

    pub fn showing_json_entries(&self, shown: usize, total: usize, list: bool) -> String {
        (self.showing_json_entries)(shown, total, list)
    }

    pub fn hidden_entries(&self, count: usize) -> String {
        (self.hidden_entries)(count)
    }

    pub fn more_json_entries(&self, count: usize) -> String {
        (self.more_json_entries)(count)
    }

    pub fn showing_lines(&self, shown: usize, total: usize) -> String {
        (self.showing_lines)(shown, total)
    }

    pub fn show_all_lines(&self, count: usize) -> String {
        (self.show_all_lines)(count)
    }

    pub fn pdf_limit(&self, limit: u64, size: Option<&str>) -> String {
        (self.pdf_limit)(limit, size)
    }

    pub fn too_large_to_preview(&self, size: &str) -> String {
        (self.too_large_to_preview)(size)
    }

    pub fn readme_failed(&self, name: &str) -> String {
        (self.readme_failed)(name)
    }

    pub fn reveal_in_tree(&self, path: &str) -> String {
        (self.reveal_in_tree)(path)
    }

    pub fn file_count(&self, count: usize) -> String {
        (self.file_count)(count)
    }

    pub fn no_file_matches(&self, query: &str) -> String {
        (self.no_file_matches)(query)
    }

    pub fn no_match_in_folders(&self, count: usize) -> String {
        (self.no_match_in_folders)(count)
    }

    pub fn committed(&self, ago: &str) -> String {
        (self.committed)(ago)
    }

    pub fn browse_files_at(&self, hash: &str) -> String {
        (self.browse_files_at)(hash)
    }

    pub fn files_changed(&self, count: usize) -> String {
        (self.files_changed)(count)
    }

    pub fn files_changed_at_least(&self, count: usize) -> String {
        (self.files_changed_at_least)(count)
    }

    pub fn changes_to(&self, name: &str) -> String {
        (self.changes_to)(name)
    }

    pub fn diff_old_side(&self, name: &str) -> String {
        (self.diff_old_side)(name)
    }

    pub fn diff_new_side(&self, name: &str) -> String {
        (self.diff_new_side)(name)
    }

    pub fn diff_stats(&self, additions: usize, deletions: usize) -> String {
        (self.diff_stats)(additions, deletions)
    }

    pub fn renamed_from(&self, path: &str) -> String {
        (self.renamed_from)(path)
    }

    pub fn hidden_lines(&self, count: usize) -> String {
        (self.hidden_lines)(count)
    }

    pub fn diff_mode_only(&self, from: &str, to: &str) -> String {
        (self.diff_mode_only)(from, to)
    }

    pub fn diff_truncated(&self, shown: usize, omitted: Option<usize>) -> String {
        (self.diff_truncated)(shown, omitted)
    }

    pub fn commits_ahead(&self, count: usize) -> String {
        (self.commits_ahead)(count)
    }

    pub fn token_scope(&self, scope: TokenScope) -> String {
        (self.token_scope)(scope)
    }

    pub fn created(&self, ago: &str) -> String {
        (self.created)(ago)
    }

    pub fn expires(&self, date: &str) -> String {
        (self.expires)(date)
    }

    pub fn expired(&self, ago: &str) -> String {
        (self.expired)(ago)
    }

    pub fn token_actions_for(&self, id: &str) -> String {
        (self.token_actions_for)(id)
    }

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
