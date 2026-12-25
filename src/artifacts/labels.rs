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
/// Change fields or replace methods to translate the block. The fields are
/// public so one demo can override some labels without building a new struct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    // Shared
    pub loading: String,
    pub something_went_wrong: String,
    pub action_unavailable: String,
    pub permission_denied: String,
    pub search_unavailable: String,
    pub access_denied: String,
    pub temporarily_unavailable: String,
    pub missing_resource: String,
    pub refresh_failed: String,
    pub search_failed: String,
    pub retry_page: String,
    pub retry_commits: String,
    pub create_from_scratch: String,
    pub import_from_existing: String,
    pub import_existing: String,
    pub search_repositories: String,
    pub try_again: String,
    pub load_more: String,

    // Repository list
    pub repositories: String,
    pub new_repository: String,
    pub partial_repositories: String,
    pub partial_list_title: String,
    pub partial_list_hint: String,
    pub partial_search_title: String,
    pub partial_search_hint: String,
    pub load_repositories_failed: String,
    pub load_more_repositories_failed: String,
    pub no_repositories: String,
    pub no_repositories_can_create: String,
    pub no_repositories_hint: String,
    pub no_pushes: String,

    // Create form
    pub how_to_start: String,
    pub start_empty: String,
    pub start_import: String,
    pub source_url: String,
    pub source_url_rule: String,
    pub branch: String,
    pub branch_placeholder: String,
    pub name: String,
    pub name_rule: String,
    pub description: String,
    pub cancel: String,
    pub create_repository: String,
    pub import_repository: String,
    pub create_failed: String,
    pub import_failed: String,

    // Repository header and actions
    pub switch_repository: String,
    pub all_repositories: String,
    pub repository_crumbs: String,
    pub back_to_repositories: String,
    pub fork: String,
    pub fork_name: String,
    pub fork_repository: String,
    pub fork_failed: String,
    pub delete: String,
    pub repository_actions: String,
    pub close: String,
    pub delete_description: String,
    pub delete_confirm_label: String,
    pub keep_repository: String,
    pub delete_repository: String,
    pub delete_failed: String,
    pub show_more: String,
    pub show_less: String,

    // Clone menu
    pub clone: String,
    pub copy_clone_command: String,
    pub no_remote: String,
    pub no_remote_description: String,
    pub git_url: String,
    pub token_failed: String,
    pub copied: String,

    // Tabs and path bar
    pub repository_tabs: String,
    pub files: String,
    pub collapse_file_sidebar: String,
    pub expand_file_sidebar: String,
    pub commits: String,
    pub tokens: String,
    pub path: String,
    pub parent_folders: String,
    pub find_file: String,
    pub branch_or_tag: String,
    pub branches: String,
    pub tags: String,
    pub commit_ref: String,
    pub find_ref: String,
    pub no_ref_matches: String,
    pub refs_failed: String,
    pub switch_branch: String,
    pub default_branch: String,
    pub recent_files: String,

    // Files
    pub list_files_failed: String,
    pub empty_repository: String,
    pub clone_hint: String,
    pub empty_repository_hint: String,
    pub empty_folder: String,
    pub submodule: String,
    pub symlink: String,

    // File view
    pub view: String,
    pub preview: String,
    pub code: String,
    pub copy_failed: String,
    pub clone_copy_failed: String,
    pub copy_path: String,
    pub download: String,
    pub binary_file: String,
    pub binary_file_hint: String,
    pub binary_no_download: String,
    pub open_as_plain_text: String,
    pub large_file_hint: String,
    pub view_raw: String,
    pub pdf_too_large: String,
    pub show_anyway: String,
    pub loading_preview: String,
    pub preview_failed: String,
    pub show_code: String,
    pub show_preview: String,
    pub file_actions: String,
    pub image: String,
    pub table: String,
    pub no_message: String,

    // Finder
    pub find_file_by_name: String,
    pub cancel_search: String,
    pub read_file_list_failed: String,
    pub read_mobile_tree_failed: String,
    pub file_list_inline_error: String,
    pub file_notifications: String,
    pub dismiss: String,
    pub retrying: String,
    pub search_too_large: String,
    pub reading_file_list: String,
    pub keep_searching: String,

    // Commits
    pub load_commits_failed: String,
    pub load_more_commits_failed: String,
    pub no_commits: String,
    pub no_commits_hint: String,
    pub browse_files: String,
    pub agent: String,

    // One commit
    pub all_commits: String,
    pub load_commit_failed: String,
    pub parent_missing: String,
    pub parent: String,
    pub first_commit: String,
    pub no_files_changed: String,
    pub too_many_files_changed: String,
    pub changed_files: String,
    pub file_status: FileStatusLabels,

    // Diffs
    pub diff_options: String,
    pub diff_layout: String,
    pub diff_unified: String,
    pub diff_split: String,
    pub line_added: String,
    pub line_removed: String,
    pub expand_up: String,
    pub expand_down: String,
    pub expand_all: String,
    pub diff_binary: String,
    pub diff_too_large: String,
    pub diff_rename_only: String,
    pub diff_empty: String,
    pub approximate_diff: String,
    pub approximate_diff_note: String,
    pub collapse_all_files: String,
    pub expand_all_files: String,
    pub load_diff_failed: String,

    // Compare
    pub compare: String,
    pub compare_title: String,
    pub compare_base: String,
    pub compare_head: String,
    pub compare_failed: String,
    pub compare_empty: String,
    pub compare_empty_hint: String,
    pub compare_nothing_hint: String,
    pub compare_files: String,
    pub compare_commits: String,
    pub compare_views: String,

    // Tokens
    pub load_tokens_failed: String,
    pub no_tokens: String,
    pub no_tokens_hint: String,
    pub token_state: TokenStateLabels,
    pub revoke: String,
    pub token_actions: String,
    pub revoke_token_title: String,
    pub revoke_token_hint: String,
    pub revoke_token: String,
    pub keep: String,
    pub revoke_failed: String,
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
        }
    }
}

impl Labels {
    pub fn match_count(&self, shown: usize, total: usize) -> String {
        format!("{shown} of {total}{}", if total == 1 { " match" } else { " matches" })
    }

    /// How long ago a time in Unix milliseconds was.
    pub fn time_ago(&self, ms: i64) -> String {
        util::time_ago_ms(ms, util::now_millis())
    }

    pub fn no_repository_matches(&self, query: &str) -> String {
        format!("No repositories match “{query}”")
    }

    pub fn pushed(&self, ago: &str) -> String {
        format!("Pushed {ago}")
    }

    pub fn open_failed(&self, repo: &str) -> String {
        format!("Couldn’t open {repo}")
    }

    pub fn fork_title(&self, repo: &str) -> String {
        format!("Fork {repo}")
    }

    pub fn copy_to_clipboard(&self, name: &str) -> String {
        format!("Copy {name} to clipboard")
    }

    pub fn delete_label(&self, repo: &str) -> String {
        format!("Delete {repo}")
    }

    pub fn clone_title(&self, repo: &str) -> String {
        format!("Clone {repo}")
    }

    pub fn clone_description(&self, scope: TokenScope) -> String {
        match scope {
            TokenScope::Write => "Copying creates a temporary read\u{2011}write token for this repository.".into(),
            TokenScope::Read => "Copying creates a temporary read\u{2011}only token for this repository.".into(),
        }
    }

    pub fn copy_row(&self, name: &str) -> String {
        format!("Copy {name}")
    }

    pub fn copied_until(&self, time: &str) -> String {
        format!("Copied · works until {time}")
    }

    pub fn ref_button(&self, git_ref: &str) -> String {
        format!("Branch or tag: {git_ref}")
    }

    pub fn files_button(&self, path: &str) -> String {
        format!("Files: {path}")
    }

    pub fn file_sheet_description(&self, git_ref: &str, count: usize) -> String {
        format!("{git_ref} · {} file{}", format_count(count), if count == 1 { "" } else { "s" })
    }

    pub fn open_folder_failed(&self, path: &str) -> String {
        format!("Couldn’t open {path}")
    }

    pub fn lines(&self, count: usize) -> String {
        format!("{} line{}", format_count(count), if count == 1 { "" } else { "s" })
    }

    pub fn contents_of(&self, name: &str) -> String {
        format!("Contents of {name}")
    }

    pub fn showing_rows(&self, shown: usize, total: usize) -> String {
        format!("Showing the first {} of {} rows", format_count(shown), format_count(total))
    }

    pub fn json_entries(&self, count: usize, list: bool) -> String {
        let noun = if list {
            if count == 1 { "item" } else { "items" }
        } else if count == 1 {
            "key"
        } else {
            "keys"
        };
        format!("{} {noun}", format_count(count))
    }

    pub fn showing_json_entries(&self, shown: usize, total: usize, list: bool) -> String {
        format!(
            "Showing the first {} of {} {}",
            format_count(shown),
            format_count(total),
            if list { "items" } else { "keys" }
        )
    }

    pub fn hidden_entries(&self, count: usize) -> String {
        format!("{} entries hidden across groups", format_count(count))
    }

    pub fn more_json_entries(&self, count: usize) -> String {
        format!("{} more", format_count(count))
    }

    pub fn showing_lines(&self, shown: usize, total: usize) -> String {
        format!("Showing the first {} of {} lines.", format_count(shown), format_count(total))
    }

    pub fn show_all_lines(&self, count: usize) -> String {
        format!("Show all {} lines", format_count(count))
    }

    pub fn pdf_limit(&self, limit: u64, size: Option<&str>) -> String {
        match size {
            Some(size) => format!("This PDF is {size}. The limit is {limit} MB."),
            None => format!("This PDF exceeds the {limit} MB preview limit."),
        }
    }

    pub fn too_large_to_preview(&self, size: &str) -> String {
        format!("This file is too large to preview ({size}).")
    }

    pub fn readme_failed(&self, name: &str) -> String {
        format!("Couldn’t load {name}")
    }

    pub fn reveal_in_tree(&self, path: &str) -> String {
        format!("Reveal {path} in file tree")
    }

    pub fn file_count(&self, count: usize) -> String {
        format!("{count} file{}. Type part of a name.", if count == 1 { "" } else { "s" })
    }

    pub fn no_file_matches(&self, query: &str) -> String {
        format!("No file matches “{query}”")
    }

    pub fn no_match_in_folders(&self, count: usize) -> String {
        format!("No match in the {} {} read so far", format_count(count), if count == 1 { "folder" } else { "folders" })
    }

    pub fn committed(&self, ago: &str) -> String {
        format!("committed {ago}")
    }

    pub fn browse_files_at(&self, hash: &str) -> String {
        format!("Browse files at {hash}")
    }

    pub fn files_changed(&self, count: usize) -> String {
        format!("{} file{} changed", format_count(count), if count == 1 { "" } else { "s" })
    }

    pub fn files_changed_at_least(&self, count: usize) -> String {
        format!("{}+ files changed", format_count(count))
    }

    pub fn changes_to(&self, name: &str) -> String {
        format!("Changes to {name}")
    }

    pub fn diff_old_side(&self, name: &str) -> String {
        format!("{name} before")
    }

    pub fn diff_new_side(&self, name: &str) -> String {
        format!("{name} after")
    }

    pub fn diff_stats(&self, additions: usize, deletions: usize) -> String {
        format!(
            "{} addition{}, {} deletion{}",
            format_count(additions),
            if additions == 1 { "" } else { "s" },
            format_count(deletions),
            if deletions == 1 { "" } else { "s" }
        )
    }

    pub fn renamed_from(&self, path: &str) -> String {
        format!("Renamed from {path}")
    }

    pub fn hidden_lines(&self, count: usize) -> String {
        format!("{} hidden line{}", format_count(count), if count == 1 { "" } else { "s" })
    }

    pub fn diff_mode_only(&self, from: &str, to: &str) -> String {
        format!("File mode changed from {from} to {to}.")
    }

    pub fn diff_truncated(&self, shown: usize, omitted: Option<usize>) -> String {
        match omitted {
            Some(omitted) if omitted != 0 => {
                format!("Showing {} changed files. {} more were left out.", format_count(shown), format_count(omitted))
            }
            _ => format!("Showing the first {} changed files. More were left out.", format_count(shown)),
        }
    }

    pub fn commits_ahead(&self, count: usize) -> String {
        format!("{} commit{}", format_count(count), if count == 1 { "" } else { "s" })
    }

    pub fn token_scope(&self, scope: TokenScope) -> String {
        match scope {
            TokenScope::Write => "Read-write".into(),
            TokenScope::Read => "Read-only".into(),
        }
    }

    pub fn created(&self, ago: &str) -> String {
        format!("Created {ago}")
    }

    pub fn expires(&self, date: &str) -> String {
        format!("Expires {date}")
    }

    pub fn expired(&self, ago: &str) -> String {
        format!("Expired {ago}")
    }

    pub fn token_actions_for(&self, id: &str) -> String {
        format!("Actions for token {id}")
    }

    pub fn revoke_token_for(&self, id: &str) -> String {
        format!("Revoke token {id}")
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
