//! Shared data for the Artifacts block.
//!
//! The app loads the data and passes it in. These types name every field the
//! block reads, so the parts never work with untyped maps.

use rune::El;

use super::commits::AvatarPhotos;
use super::file_tree::FileTreeIndex;
use super::previews::ArtifactsPreview;
use crate::Theme;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

/// An error the block can show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactsError {
    pub message: String,
    /// The machine-readable reason, when the loader gives one. It picks the error copy and actions.
    pub code: Option<ErrorCode>,
    /// The HTTP status, when the loader gives one. 403 means access denied and 413 a size limit.
    pub status: Option<u16>,
}

/// A machine-readable reason an Artifacts request failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorCode {
    /// `"FORBIDDEN"` or `403`. Retry is hidden.
    Forbidden,
    /// `"NOT_FOUND"` or `404`.
    NotFound,
    /// `"REF_NOT_FOUND"`.
    RefNotFound,
    /// `"IS_DIRECTORY"`. A failed file load opens the folder instead.
    IsDirectory,
    /// `"SEARCH_LIMIT"`. The tree is too large to search by folder.
    SearchLimit,
    /// A quota code: `10307`, `10308` or `10309`.
    Quota(u16),
    Other(String),
}

impl ErrorCode {
    /// Reads a code from a loader's string or number.
    pub fn parse(value: &str) -> Option<ErrorCode> {
        Some(match value {
            "FORBIDDEN" | "403" => ErrorCode::Forbidden,
            "NOT_FOUND" | "404" => ErrorCode::NotFound,
            "REF_NOT_FOUND" => ErrorCode::RefNotFound,
            "IS_DIRECTORY" => ErrorCode::IsDirectory,
            "SEARCH_LIMIT" => ErrorCode::SearchLimit,
            "10307" => ErrorCode::Quota(10307),
            "10308" => ErrorCode::Quota(10308),
            "10309" => ErrorCode::Quota(10309),
            "" => return None,
            other => ErrorCode::Other(other.to_owned()),
        })
    }

    /// The string form, as a loader or URL would write it.
    pub fn as_str(&self) -> String {
        match self {
            ErrorCode::Forbidden => "FORBIDDEN".into(),
            ErrorCode::NotFound => "NOT_FOUND".into(),
            ErrorCode::RefNotFound => "REF_NOT_FOUND".into(),
            ErrorCode::IsDirectory => "IS_DIRECTORY".into(),
            ErrorCode::SearchLimit => "SEARCH_LIMIT".into(),
            ErrorCode::Quota(code) => code.to_string(),
            ErrorCode::Other(value) => value.clone(),
        }
    }
}

impl ArtifactsError {
    pub fn new(message: impl Into<String>) -> ArtifactsError {
        ArtifactsError { message: message.into(), code: None, status: None }
    }

    pub fn code(mut self, code: ErrorCode) -> Self {
        self.code = Some(code);
        self
    }

    pub fn status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    /// True when the viewer has no permission to read this resource.
    pub fn is_access_denied(&self) -> bool {
        self.status == Some(403)
            || matches!(&self.code, Some(ErrorCode::Forbidden))
            || matches!(&self.code, Some(ErrorCode::Other(c)) if c == "403")
    }

    /// True when a limit on the server refused the request.
    pub fn is_size_limit(&self) -> bool {
        self.status == Some(413) || matches!(&self.code, Some(ErrorCode::Other(c)) if c == "413")
    }

    /// The message of a quota error, when it has one.
    pub fn quota_message(&self) -> Option<String> {
        if !matches!(self.code, Some(ErrorCode::Quota(_))) {
            return None;
        }
        let message = self.message.trim();
        (!message.is_empty()).then(|| message.to_owned())
    }
}

impl fmt::Display for ArtifactsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ArtifactsError {}

/// A repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Repo {
    pub name: String,
    /// The namespace the repository lives in, when the list covers several.
    pub namespace: Option<String>,
    pub description: Option<String>,
    /// Stored metadata; prefer [`Refs::default_branch`].
    pub default_branch: Option<String>,
    /// ISO 8601, or `None` when nothing has been pushed.
    pub last_push_at: Option<String>,
    /// Fork or import source, such as `https://github.com/owner/repo`.
    pub source: Option<String>,
    /// HTTPS git remote, needed for the clone commands.
    pub remote: Option<String>,
}

/// A git author or committer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
}

/// ISO 8601 or Unix seconds, as the loaders return them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Timestamp {
    Iso(String),
    UnixSeconds(i64),
}

impl Default for Timestamp {
    fn default() -> Timestamp {
        Timestamp::Iso(String::new())
    }
}

impl Timestamp {
    pub fn iso(value: impl Into<String>) -> Timestamp {
        Timestamp::Iso(value.into())
    }

    pub fn seconds(value: i64) -> Timestamp {
        Timestamp::UnixSeconds(value)
    }

    /// Milliseconds since the Unix epoch.
    pub fn millis(&self) -> Option<i64> {
        match self {
            Timestamp::UnixSeconds(seconds) => Some(seconds.saturating_mul(1000)),
            Timestamp::Iso(value) => parse_iso(value),
        }
    }

    /// The timestamp as ISO 8601 in UTC, when it is valid.
    pub fn to_iso(&self) -> Option<String> {
        match self {
            Timestamp::Iso(value) => Some(value.clone()),
            Timestamp::UnixSeconds(seconds) => Some(iso_from_millis(seconds.saturating_mul(1000))),
        }
    }
}

/// A commit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Commit {
    /// The commit hash. Views show its first seven characters.
    pub hash: String,
    pub message: String,
    pub author: Person,
    /// The committer, when known.
    pub committer: Option<Person>,
    /// The parent hashes, in order. Empty for a root commit.
    pub parents: Vec<String>,
    /// When the commit was committed.
    pub committed_at: Timestamp,
    /// When the commit was authored, when known.
    pub authored_at: Option<Timestamp>,
}

/// A branch or tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefEntry {
    pub name: String,
    pub hash: String,
}

/// Branches and tags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refs {
    /// The branch git `HEAD` points to. `None` for an empty repository.
    pub default_branch: Option<String>,
    pub branches: Vec<RefEntry>,
    pub tags: Vec<RefEntry>,
}

/// What kind of thing a folder entry is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeEntryType {
    Tree,
    #[default]
    Blob,
    Symlink,
    Gitlink,
    Exec,
}

impl TreeEntryType {
    /// The lowercase name the loaders use, such as `"blob"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            TreeEntryType::Tree => "tree",
            TreeEntryType::Blob => "blob",
            TreeEntryType::Symlink => "symlink",
            TreeEntryType::Gitlink => "gitlink",
            TreeEntryType::Exec => "exec",
        }
    }
}

/// One entry of a folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeEntry {
    pub name: String,
    /// What kind of entry this is. The tree shows a folder icon for `Tree` and a submodule badge for `Gitlink`.
    pub kind: TreeEntryType,
    /// The git object hash, when known.
    pub hash: Option<String>,
    /// The git file mode, when known.
    pub mode: Option<String>,
}

/// The wrapper a loader puts around a file's text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileContents {
    pub contents: String,
}

/// A file's contents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileData {
    /// Path from the repository root.
    pub path: String,
    /// Complete decoded UTF-8 text, empty for binary files.
    pub file: FileContents,
    /// Whether the file is binary. Binary files have empty `file`.
    pub is_binary: bool,
    /// Size in bytes. Supply this and `line_count` to skip measuring.
    pub size: Option<u64>,
    /// The number of lines, when known. Saves measuring the text.
    pub line_count: Option<usize>,
    /// Where the raw bytes can be fetched, for previews and Download.
    pub url: Option<String>,
}

/// How a commit changed a file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChangeStatus {
    #[default]
    Added,
    Modified,
    Deleted,
    Renamed,
}

impl ChangeStatus {
    /// The lowercase name, such as `"modified"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            ChangeStatus::Added => "added",
            ChangeStatus::Modified => "modified",
            ChangeStatus::Deleted => "deleted",
            ChangeStatus::Renamed => "renamed",
        }
    }
}

/// A file a commit touched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangedFile {
    /// The path after the commit.
    pub path: String,
    /// The path before the commit, for a renamed file.
    pub old_path: Option<String>,
    /// How the commit changed the file.
    pub status: ChangeStatus,
}

/// One commit and, when available, every file it changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommitDetail {
    pub commit: Commit,
    /// The first parent's hash.
    pub parent: Option<String>,
    /// All changed files. `None` when too many files changed to enumerate.
    pub files: Option<Vec<ChangedFile>>,
    /// The parent is not stored (a shallow import).
    pub parent_missing: bool,
    /// Limits left out some changed files.
    pub truncated: bool,
    /// How many changed files were left out, when known.
    pub omitted_files: Option<usize>,
}

/// What kind of diff a file has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffFileKind {
    #[default]
    Text,
    Binary,
    TooLarge,
}

/// One side of a diffed file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffFileContents {
    /// The complete text of the side.
    pub contents: String,
    pub name: Option<String>,
    pub cache_key: Option<String>,
    pub lang: Option<String>,
}

/// One file in a commit diff or compare result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffFile {
    pub path: String,
    /// The previous path, for a renamed or copied file.
    pub old_path: Option<String>,
    /// How the diff changed the file.
    pub status: ChangeStatus,
    /// Whether the diff shows text, a binary notice or a too-large notice.
    pub kind: DiffFileKind,
    /// The number of added lines.
    pub additions: u32,
    /// The number of deleted lines.
    pub deletions: u32,
    /// Standard unified diff patch string.
    pub patch: String,
    /// Full text of each side, when available.
    pub old_file: Option<DiffFileContents>,
    /// The new side's text, when the loader sends it.
    pub new_file: Option<DiffFileContents>,
    /// The old side's git object hash, when known.
    pub old_hash: Option<String>,
    /// The new side's git object hash, when known.
    pub new_hash: Option<String>,
    /// The old side's git file mode, when known.
    pub old_mode: Option<String>,
    /// The new side's git file mode, when known.
    pub new_mode: Option<String>,
    /// Whether the file is binary. True hides the lines even when `kind` says text.
    pub is_binary: bool,
    /// The diff fell back to a coarse delete and insert hunk.
    pub approximate: bool,
}

/// Totals over a diff.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffStats {
    /// The number of files changed.
    pub files_changed: usize,
    /// The number of added lines across all files.
    pub additions: u32,
    /// The number of deleted lines across all files.
    pub deletions: u32,
}

/// One commit with full per-file diffs against its first parent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommitDiff {
    pub commit: Commit,
    /// The first parent's hash, or `None` for a root commit.
    pub parent: Option<String>,
    /// Whether the parent commit is not stored, as in a shallow import.
    pub parent_missing: bool,
    pub files: Vec<DiffFile>,
    /// Whether some changed files were left out.
    pub truncated: bool,
    /// How many changed files were left out, when known.
    pub omitted_files: Option<usize>,
    /// The aggregate totals over `files`, when the loader precomputes them.
    pub stats: Option<DiffStats>,
}

/// Diff between two revisions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompareDiff {
    pub base: Commit,
    pub head: Commit,
    pub files: Vec<DiffFile>,
    /// Present in branch mode: the `git merge-base` commit.
    pub merge_base: Option<Commit>,
    /// Present in branch mode: tip commit of `base`.
    pub base_tip: Option<Commit>,
    /// Present in branch mode: commits only on `head`, oldest first.
    pub commits: Option<Vec<Commit>>,
    /// Whether some changed files were left out.
    pub truncated: bool,
    /// How many changed files were left out, when known.
    pub omitted_files: Option<usize>,
    /// The aggregate totals over `files`, when the loader precomputes them.
    pub stats: Option<DiffStats>,
}

/// How a diff lays out its lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffMode {
    Unified,
    #[default]
    Split,
}

impl DiffMode {
    /// The lowercase name: `"unified"` or `"split"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            DiffMode::Unified => "unified",
            DiffMode::Split => "split",
        }
    }
}

/// What the diff lines renderer gets for one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderDiffInput {
    pub path: String,
    /// The previous path, for a renamed or copied file.
    pub old_path: Option<String>,
    /// How the file changed.
    pub status: ChangeStatus,
    pub kind: DiffFileKind,
    /// A unified diff patch for the file. Without one, the block diffs `old_contents` and `new_contents`.
    pub patch: Option<String>,
    /// The old side's full text, when available. With `new_contents`, it lets hidden lines expand.
    pub old_contents: Option<String>,
    /// The new side's full text, when available. With `old_contents`, it lets hidden lines expand.
    pub new_contents: Option<String>,
    /// The old side's git file mode, when known.
    pub old_mode: Option<String>,
    /// The new side's git file mode, when known.
    pub new_mode: Option<String>,
    /// The number of added lines, when known.
    pub additions: Option<u32>,
    /// The number of deleted lines, when known.
    pub deletions: Option<u32>,
    /// Whether the diff fell back to a coarse delete and insert hunk.
    pub approximate: bool,
    /// The layout to draw the lines in.
    pub mode: DiffMode,
}

/// What `compare` asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompareArgs {
    pub namespace: String,
    pub repo: String,
    /// Base branch, tag or commit hash. Empty for the default branch.
    pub base: String,
    /// Head branch, tag or commit hash. Empty for the default branch.
    pub head: String,
    /// Whether the comparison uses three dots (branch) or two dots (commit).
    pub mode: CompareMode,
}

/// What the local code view gets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderCodeInput {
    /// Path from the repository root; its extension names the language.
    pub path: String,
    pub contents: String,
    /// `contents` split into lines, without a trailing empty line.
    pub lines: Vec<String>,
    /// The file is long, so `contents` and `lines` hold only its start.
    pub truncated: bool,
}

/// Draws a custom file icon for a repository path. Return `None` to fall back to a matching preview icon or
/// the built-in glyph.
pub type FileIconRenderer = Rc<dyn Fn(&str) -> Option<El>>;

/// Draws a file's diff lines instead of the built-in viewer. The block keeps drawing the file header.
pub type DiffRenderer = Rc<dyn Fn(&RenderDiffInput) -> El>;

/// Draws a file's code instead of the built-in viewer. Return [`artifacts_code`](super::artifacts_code) to keep the
/// built-in one for some files.
pub type CodeRenderer = Rc<dyn Fn(&RenderCodeInput, &Theme) -> El>;

/// Gives a place in the block an address: `None` is the repository list.
///
/// The block puts the address on its places as a link. On the web the places become real links,
/// so Cmd-click, middle click and copying the address work; in a native window they stay presses.
pub type HrefFn = Rc<dyn Fn(Option<&Location>) -> String>;

/// Gives a repository path inside Markdown its address, when the block links places.
pub type MarkdownHref = Rc<dyn Fn(&str) -> Option<String>>;

/// What a token may do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenScope {
    #[default]
    Read,
    Write,
}

impl TokenScope {
    /// The lowercase name: `"read"` or `"write"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenScope::Read => "read",
            TokenScope::Write => "write",
        }
    }
}

/// Whether a token still works.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenState {
    #[default]
    Active,
    Expired,
    Revoked,
}

impl TokenState {
    /// The lowercase name: `"active"`, `"expired"` or `"revoked"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            TokenState::Active => "active",
            TokenState::Expired => "expired",
            TokenState::Revoked => "revoked",
        }
    }
}

/// A repository token's metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub id: String,
    pub scope: TokenScope,
    pub state: TokenState,
    /// When the token was created.
    pub created_at: Timestamp,
    /// When the token expires.
    pub expires_at: Timestamp,
}

/// A token just minted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewToken {
    /// The secret token text, used in the clone command. It is never shown on screen.
    pub plaintext: String,
    pub scope: TokenScope,
    /// When the token expires.
    pub expires_at: Timestamp,
}

/// The repository tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Files,
    Commits,
    Tokens,
    Compare,
}

impl Tab {
    /// The lowercase name, such as `"commits"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Tab::Files => "files",
            Tab::Commits => "commits",
            Tab::Tokens => "tokens",
            Tab::Compare => "compare",
        }
    }

    /// Parses a tab from its lowercase name. Unknown names return `None`.
    pub fn parse(value: &str) -> Option<Tab> {
        Some(match value {
            "files" => Tab::Files,
            "commits" => Tab::Commits,
            "tokens" => Tab::Tokens,
            "compare" => Tab::Compare,
            _ => return None,
        })
    }
}

/// Which diff `compare` asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompareMode {
    /// Three-dot `base...head` diff from the merge base.
    #[default]
    Branch,
    /// Two-dot `base..head` diff between the two trees.
    Commit,
}

/// A repository and where in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoLocation {
    /// With several namespaces: the repository's namespace.
    pub namespace: Option<String>,
    /// The repository name.
    pub repo: String,
    /// Default `Tab::Files`.
    pub tab: Tab,
    /// Branch, tag or commit hash. Empty for the default branch.
    pub git_ref: String,
    /// The open folder, from the repository root. Empty for the root.
    pub path: String,
    /// The open file, on the files tab.
    pub file: Option<String>,
    /// Show the open file's Code instead of its Preview.
    pub plain: bool,
    /// The open commit, on the commits tab.
    pub commit: Option<String>,
    /// On the compare tab: the base revision. Empty for the default branch.
    pub base: String,
    /// On the compare tab: the head revision. Empty for the default branch.
    pub head: String,
    /// Whether the compare tab uses a branch or a commit diff.
    pub compare_mode: CompareMode,
}

impl RepoLocation {
    /// The repository root on the files tab, at the default branch.
    pub fn new(repo: impl Into<String>) -> RepoLocation {
        RepoLocation { repo: repo.into(), ..RepoLocation::default() }
    }

    pub fn namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = Some(namespace.into());
        self
    }

    pub fn tab(mut self, tab: Tab) -> Self {
        self.tab = tab;
        self
    }

    pub fn git_ref(mut self, git_ref: impl Into<String>) -> Self {
        self.git_ref = git_ref.into();
        self
    }

    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }

    pub fn file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    pub fn commit(mut self, commit: impl Into<String>) -> Self {
        self.commit = Some(commit.into());
        self
    }

    pub fn base(mut self, base: impl Into<String>) -> Self {
        self.base = base.into();
        self
    }

    pub fn head(mut self, head: impl Into<String>) -> Self {
        self.head = head.into();
        self
    }

    pub fn compare_mode(mut self, mode: CompareMode) -> Self {
        self.compare_mode = mode;
        self
    }
}

/// Whether a new repository starts empty or imports a remote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CreateMode {
    #[default]
    Empty,
    Import,
}

impl CreateMode {
    /// The lowercase name: `"empty"` or `"import"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            CreateMode::Empty => "empty",
            CreateMode::Import => "import",
        }
    }
}

/// The create form, as a place you can link to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateLocation {
    /// `None` picks the first available mode.
    pub mode: Option<CreateMode>,
    pub namespace: Option<String>,
}

/// A place in the block, or `None` for the repository list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    Repo(RepoLocation),
    Create(CreateLocation),
}

impl From<RepoLocation> for Location {
    fn from(location: RepoLocation) -> Location {
        Location::Repo(location)
    }
}

impl From<CreateLocation> for Location {
    fn from(location: CreateLocation) -> Location {
        Location::Create(location)
    }
}

impl Location {
    /// The repository location, or `None` for the create form.
    pub fn repo(&self) -> Option<&RepoLocation> {
        match self {
            Location::Repo(location) => Some(location),
            Location::Create(_) => None,
        }
    }

    /// The repository location for edits, or `None` for the create form.
    pub fn repo_mut(&mut self) -> Option<&mut RepoLocation> {
        match self {
            Location::Repo(location) => Some(location),
            Location::Create(_) => None,
        }
    }

    /// The namespace of either location, when one is chosen.
    pub fn namespace(&self) -> Option<&str> {
        match self {
            Location::Repo(location) => location.namespace.as_deref(),
            Location::Create(location) => location.namespace.as_deref(),
        }
    }
}

/// A repository for a loader or action. An empty namespace uses the server default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoTarget {
    pub namespace: String,
    pub repo: String,
}

/// What the create form submits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateRepoInput {
    /// Whether the form creates an empty repository or imports one.
    pub mode: CreateMode,
    pub namespace: String,
    pub name: String,
    /// The repository description, when one is given.
    pub description: Option<String>,
    /// Import only.
    pub url: Option<String>,
    /// Import only.
    pub branch: Option<String>,
}

/// How the block shows a commit author.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Author {
    /// The display name; defaults to the git name.
    pub name: Option<String>,
    /// The photo URL, passed to your `photos` callback for decoding. Initials show without a decoded photo.
    pub avatar_url: Option<String>,
    /// Whether the author is an agent. Defaults to the `[bot]` name and email check.
    pub agent: Option<bool>,
    /// The profile URL. When set, the author's name becomes a link.
    pub href: Option<String>,
}

/// An author as the block shows them, every field filled in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownAuthor {
    pub name: String,
    /// The photo URL, when there is one.
    pub avatar_url: Option<String>,
    /// Whether the author is an agent.
    pub agent: bool,
    /// The profile URL. When set, the author's name becomes a link.
    pub href: Option<String>,
}

/// Answers from `getAuthor` and `loadAuthors`, keyed by lowercased email.
#[derive(Clone, Debug, Default)]
pub struct AuthorDirectory {
    /// Answers from `getAuthor`, keyed by trimmed lowercased email.
    pub direct: BTreeMap<String, Option<Author>>,
    /// Answers from `loadAuthors`, keyed by trimmed lowercased email.
    pub loaded: BTreeMap<String, Option<Author>>,
}

impl AuthorDirectory {
    /// Records what `getAuthor` said about `person`.
    pub fn set_direct(&mut self, person: &Person, author: Option<Author>) {
        self.direct.insert(person.email.trim().to_lowercase(), author);
    }

    /// Records what `loadAuthors` said about `person`.
    pub fn set_loaded(&mut self, person: &Person, author: Option<Author>) {
        self.loaded.insert(person.email.trim().to_lowercase(), author);
    }

    /// How the block shows `person`: `getAuthor` first, then `loadAuthors`,
    /// then the git name and the `[bot]` check.
    pub fn shown(&self, person: &Person) -> ShownAuthor {
        let key = person.email.trim().to_lowercase();
        let own = self.direct.get(&key).and_then(Option::as_ref);
        let loaded = self.loaded.get(&key).and_then(Option::as_ref);
        let name = own
            .and_then(|a| a.name.clone())
            .or_else(|| loaded.and_then(|a| a.name.clone()))
            .unwrap_or_else(|| person.name.clone());
        ShownAuthor {
            name,
            avatar_url: own.and_then(|a| a.avatar_url.clone()).or_else(|| loaded.and_then(|a| a.avatar_url.clone())),
            agent: own
                .and_then(|a| a.agent)
                .or_else(|| loaded.and_then(|a| a.agent))
                .unwrap_or_else(|| looks_like_bot(person)),
            href: own.and_then(|a| a.href.clone()).or_else(|| loaded.and_then(|a| a.href.clone())),
        }
    }
}

/// `dependabot[bot]`-style names and emails, the git convention for bots.
pub fn looks_like_bot(person: &Person) -> bool {
    let name = person.name.to_lowercase();
    let email = person.email.to_lowercase();
    name.contains("[bot]") || email.contains("[bot]@")
}

/// The clone popover's input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloneInput {
    /// The repository to clone.
    pub repo: Repo,
    /// The HTTPS remote URL, when the repository has one.
    pub remote: String,
    /// The namespace of the clone target, when one is chosen.
    pub namespace: Option<String>,
    /// The token to put in the clone command, when one was minted.
    pub token: Option<NewToken>,
}

/// The clone popover's command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloneCommands {
    /// The `git clone` command line to copy.
    pub git: String,
}

/// One page of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    /// The cursor for the next page, when there is one. Pass it back to load the next page.
    pub cursor: Option<String>,
    pub has_more: bool,
    /// Some items could not be read. Retry without a cursor.
    pub partial: bool,
    /// The total number of items across all pages, when known. Shown beside the repository list heading.
    pub total_count: Option<usize>,
}

impl<T> Default for Page<T> {
    fn default() -> Page<T> {
        Page { items: Vec::new(), cursor: None, has_more: false, partial: false, total_count: None }
    }
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>) -> Page<T> {
        Page { items, ..Page::default() }
    }

    /// Sets whether another page exists.
    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = has_more;
        self
    }

    /// Sets the total number of items across all pages, when known.
    pub fn total_count(mut self, total: usize) -> Self {
        self.total_count = Some(total);
        self
    }

    /// Sets whether some items could not be read.
    pub fn partial(mut self, partial: bool) -> Self {
        self.partial = partial;
        self
    }
}

/// The four states a view can show for a resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceStatus {
    Loading,
    Error,
    Empty,
    Ready,
}

/// A loaded resource, with room for a failed reload while old data stays on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource<T> {
    /// The loaded data, when there is any.
    pub data: Option<T>,
    /// The error from the last load or reload, when it failed.
    pub error: Option<ArtifactsError>,
    /// A request is in flight while old data stays visible.
    pub fetching: bool,
}

impl<T> Default for Resource<T> {
    fn default() -> Resource<T> {
        Resource::loading()
    }
}

impl<T> Resource<T> {
    /// A resource waiting for its first result.
    pub fn loading() -> Resource<T> {
        Resource { data: None, error: None, fetching: false }
    }

    /// A resource with data and no error.
    pub fn ready(data: T) -> Resource<T> {
        Resource { data: Some(data), error: None, fetching: false }
    }

    /// A resource whose load failed and has no data.
    pub fn failed(error: ArtifactsError) -> Resource<T> {
        Resource { data: None, error: Some(error), fetching: false }
    }

    /// Old data plus a failed reload.
    pub fn stale(data: T, error: ArtifactsError) -> Resource<T> {
        Resource { data: Some(data), error: Some(error), fetching: false }
    }

    /// Marks whether a request is in flight.
    pub fn fetching(mut self, fetching: bool) -> Self {
        self.fetching = fetching;
        self
    }

    /// True when there is no data and no error yet.
    pub fn is_loading(&self) -> bool {
        self.data.is_none() && self.error.is_none()
    }

    /// True when there is data, even while a reload is pending or failed.
    pub fn is_ready(&self) -> bool {
        self.data.is_some()
    }

    /// The state to show, using your predicate to say whether the data is empty.
    pub fn status(&self, is_empty: impl Fn(&T) -> bool) -> ResourceStatus {
        if let Some(data) = &self.data {
            if is_empty(data) { ResourceStatus::Empty } else { ResourceStatus::Ready }
        } else if self.error.is_some() {
            ResourceStatus::Error
        } else {
            ResourceStatus::Loading
        }
    }

    /// Transforms the data, keeping the error and fetching flag.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Resource<U> {
        Resource { data: self.data.map(f), error: self.error, fetching: self.fetching }
    }
}

/// Whether a failed list request was the first page or a continuation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadFailure {
    Initial,
    More,
}

/// A paginated list resource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListResource<T> {
    /// The loaded page, when there is one.
    pub data: Option<Page<T>>,
    /// The error from the failed request, when it failed.
    pub error: Option<ArtifactsError>,
    /// Whether the first page or a later page failed.
    pub failed: Option<LoadFailure>,
    /// Whether a request is in flight.
    pub fetching: bool,
}

impl<T> Default for ListResource<T> {
    fn default() -> ListResource<T> {
        ListResource::loading()
    }
}

impl<T> ListResource<T> {
    /// A list waiting for its first result.
    pub fn loading() -> ListResource<T> {
        ListResource { data: None, error: None, failed: None, fetching: false }
    }

    /// A list with a loaded page.
    pub fn ready(page: Page<T>) -> ListResource<T> {
        ListResource { data: Some(page), error: None, failed: None, fetching: false }
    }

    /// A list whose first page failed and has no data.
    pub fn failed(error: ArtifactsError) -> ListResource<T> {
        ListResource { data: None, error: Some(error), failed: Some(LoadFailure::Initial), fetching: false }
    }

    /// Old page plus the error of a failed load or reload.
    pub fn stale(page: Page<T>, error: ArtifactsError, failed: LoadFailure) -> ListResource<T> {
        ListResource { data: Some(page), error: Some(error), failed: Some(failed), fetching: false }
    }

    /// Marks whether a request is in flight.
    pub fn fetching(mut self, fetching: bool) -> Self {
        self.fetching = fetching;
        self
    }

    /// The items on the loaded page, or an empty slice.
    pub fn items(&self) -> &[T] {
        self.data.as_ref().map_or(&[], |page| page.items.as_slice())
    }

    /// True when there is no data and no error yet.
    pub fn is_loading(&self) -> bool {
        self.data.is_none() && self.error.is_none()
    }

    /// The state to show, using your predicate to say whether the page is empty.
    pub fn status(&self, is_empty: impl Fn(&Page<T>) -> bool) -> ResourceStatus {
        if let Some(page) = &self.data {
            if is_empty(page) { ResourceStatus::Empty } else { ResourceStatus::Ready }
        } else if self.error.is_some() {
            ResourceStatus::Error
        } else {
            ResourceStatus::Loading
        }
    }
}

/// Folders read one by one, for apps whose full file list failed to load.
///
/// The block uses it while `paths` has an error and no data: the tree and the phone sheet open these folders,
/// and file search looks through them. Read the open folders in `ArtifactsState::expanded`, and more
/// folders when `Artifacts::on_keep_searching` runs.
#[derive(Clone, Debug, Default)]
pub struct FolderWalk {
    /// The folders read so far. The root folder is `""`.
    pub folders: FileTreeIndex,
    /// Every folder has been read, so a search that finds nothing is final.
    pub complete: bool,
    /// Folders are being read now.
    pub walking: bool,
    /// Why the search stopped early.
    pub error: Option<ArtifactsError>,
    /// The folder that could not be opened in the tree, and why.
    pub folder_error: Option<(String, ArtifactsError)>,
    /// That folder is being read again.
    pub folder_retrying: bool,
}

/// Everything the block reads for the current place.
#[derive(Clone, Debug, Default)]
pub struct ArtifactsData {
    /// The repository list for the repository screen.
    pub repos: ListResource<Repo>,
    pub repo: Resource<Repo>,
    /// The open repository's branches and tags.
    pub refs: Resource<Refs>,
    /// The entries of the open folder.
    pub tree: Resource<Vec<TreeEntry>>,
    /// The open file's data.
    pub file: Resource<FileData>,
    /// Every file path in the repository, for the finder and search.
    pub paths: Resource<Vec<String>>,
    /// Folders read one by one, for when `paths` failed.
    pub walk: FolderWalk,
    /// The repository's commit history.
    pub commits: ListResource<Commit>,
    /// The open commit's detail and changed file list.
    pub commit: Resource<CommitDetail>,
    /// The open commit's full per-file diff.
    pub commit_diff: Resource<CommitDiff>,
    /// The compare result for the compare tab.
    pub compare: Resource<CompareDiff>,
    /// The repository's tokens.
    pub tokens: ListResource<Token>,
    /// Answers for commit authors, by email.
    pub authors: AuthorDirectory,
}

/// What the root enables, which namespaces it covers and what the app draws itself.
#[derive(Clone)]
pub struct ArtifactsOptions {
    /// The namespaces the viewer may read. Empty uses the server default.
    pub namespaces: Vec<String>,
    /// Whether Clone mints a read-write token instead of a read-only one.
    pub allow_write_tokens: bool,
    /// Whether typing in the file tree searches filters the tree to matching files.
    pub filter_tree_on_search: bool,
    /// Show the back arrow to the repository list. Default `true`.
    pub back: bool,
    /// Whether the app can list tokens.
    pub has_tokens: bool,
    /// Whether the app can compare revisions.
    pub has_compare: bool,
    /// Whether the app can show full commit diffs.
    pub has_commit_diff: bool,
    /// Whether the app can mint clone tokens.
    pub can_clone: bool,
    /// Whether the app can create repositories.
    pub can_create: bool,
    /// Whether the app can import repositories.
    pub can_import: bool,
    /// Whether the app can fork repositories.
    pub can_fork: bool,
    /// Whether the app can delete repositories.
    pub can_delete: bool,
    /// The file previews. Default [`previews`](super::previews).
    pub previews: Vec<ArtifactsPreview>,
    /// The photo for an author's `avatar_url`. Without one, authors show their initials.
    pub photos: Option<AvatarPhotos>,
    /// Draws an icon for a repository path across the tree, finder, headers and diffs. Return `None` to fall
    /// back to a preview icon or the built-in glyph.
    pub render_file_icon: Option<FileIconRenderer>,
    /// Draws a file's diff lines instead of the built-in viewer. The block keeps the file header.
    pub render_diff: Option<DiffRenderer>,
    /// Draws a file's code instead of the built-in viewer. Previews and diffs do not use it.
    /// A file over 5,000 lines arrives with its start only and `truncated` set, until "Show all" is pressed.
    pub render_code: Option<CodeRenderer>,
    /// Gives a place in the block an address, for real links. `None` is the repository list.
    /// On the web the places become real links (Cmd-click, middle click, copy address); in a native window they stay presses.
    pub get_href: Option<HrefFn>,
}

impl Default for ArtifactsOptions {
    fn default() -> ArtifactsOptions {
        ArtifactsOptions {
            namespaces: Vec::new(),
            allow_write_tokens: false,
            filter_tree_on_search: false,
            back: true,
            has_tokens: false,
            has_compare: false,
            has_commit_diff: false,
            can_clone: false,
            can_create: false,
            can_import: false,
            can_fork: false,
            can_delete: false,
            previews: super::previews::previews(),
            photos: None,
            render_file_icon: None,
            render_diff: None,
            render_code: None,
            get_href: None,
        }
    }
}

/// How a move in the block happened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArtifactsNavigateDetails {
    /// True when the move corrects the last one, such as opening a folder named as a file.
    pub replace: bool,
}

/// Alias for [`ArtifactsNavigateDetails`].
pub type NavigateDetails = ArtifactsNavigateDetails;

/// Formats milliseconds since the Unix epoch as ISO 8601 in UTC.
pub fn iso_from_millis(millis: i64) -> String {
    let remainder = millis.rem_euclid(1000);
    let seconds = millis.div_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{remainder:03}Z",
        time / 3600,
        (time % 3600) / 60,
        time % 60
    )
}

/// Parses an ISO 8601 timestamp into milliseconds since the Unix epoch.
pub fn parse_iso(value: &str) -> Option<i64> {
    let bytes = value.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let year = digits(bytes, 0, 4)?;
    let month = digits(bytes, 5, 2)?;
    let day = digits(bytes, 8, 2)?;
    let hour = digits(bytes, 11, 2)?;
    let minute = digits(bytes, 14, 2)?;
    let second = digits(bytes, 17, 2)?;
    let mut at = 19;
    let mut millis = 0;
    if bytes.get(at) == Some(&b'.') {
        at += 1;
        let start = at;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
        }
        let fraction = &value[start..at];
        if fraction.is_empty() {
            return None;
        }
        let mut padded = fraction.chars().chain(std::iter::repeat('0')).take(3).collect::<String>();
        padded.truncate(3);
        millis = padded.parse::<i64>().ok()?;
    }
    let offset = match bytes.get(at) {
        None | Some(b'Z') | Some(b'z') => 0,
        Some(sign @ (b'+' | b'-')) => {
            let sign = if *sign == b'+' { 1 } else { -1 };
            let hours = digits(bytes, at + 1, 2)?;
            let minutes = digits(bytes, at + 4, 2)?;
            sign * (hours * 3600 + minutes * 60)
        }
        _ => return None,
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days = days_from_civil(year, month as u32, day as u32);
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second - offset;
    Some(seconds * 1000 + millis)
}

fn digits(bytes: &[u8], start: usize, len: usize) -> Option<i64> {
    let slice = bytes.get(start..start + len)?;
    let mut value = 0i64;
    for &byte in slice {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + i64::from(byte - b'0');
    }
    Some(value)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month as u32, day as u32)
}
