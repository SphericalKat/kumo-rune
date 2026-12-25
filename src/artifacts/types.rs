//! Shared data for the Artifacts block.
//!
//! The app loads the data and passes it in. These types name every field the
//! block reads, so the parts never work with untyped maps.

use rune::El;

use super::commits::AvatarPhotos;
use super::file_tree::FileTreeIndex;
use super::previews::ArtifactsPreview;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

/// An error the block can show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactsError {
    /// The message text.
    pub message: String,
    /// The code, when the ArtifactsError sets it.
    pub code: Option<ErrorCode>,
    /// The status, when the ArtifactsError sets it.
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
    /// Chooses the other option.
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
    /// Creates a new ArtifactsError.
    pub fn new(message: impl Into<String>) -> ArtifactsError {
        ArtifactsError { message: message.into(), code: None, status: None }
    }

    /// Sets the code of the ArtifactsError.
    pub fn code(mut self, code: ErrorCode) -> Self {
        self.code = Some(code);
        self
    }

    /// Sets the status of the ArtifactsError.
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
    /// The name text.
    pub name: String,
    /// The namespace, when the Repo sets it.
    pub namespace: Option<String>,
    /// The description, when the Repo sets it.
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
    /// The name text.
    pub name: String,
    /// The email text.
    pub email: String,
}

/// ISO 8601 or Unix seconds, as the loaders return them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Timestamp {
    /// Chooses the iso option.
    Iso(String),
    /// Chooses the unix seconds option.
    UnixSeconds(i64),
}

impl Default for Timestamp {
    fn default() -> Timestamp {
        Timestamp::Iso(String::new())
    }
}

impl Timestamp {
    /// Configures the iso of the Timestamp.
    pub fn iso(value: impl Into<String>) -> Timestamp {
        Timestamp::Iso(value.into())
    }

    /// Configures the seconds of the Timestamp.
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
    /// The hash text.
    pub hash: String,
    /// The message text.
    pub message: String,
    /// The author of the Commit.
    pub author: Person,
    /// The committer, when the Commit sets it.
    pub committer: Option<Person>,
    /// The parents entries in order.
    pub parents: Vec<String>,
    /// The committed at of the Commit.
    pub committed_at: Timestamp,
    /// The authored at, when the Commit sets it.
    pub authored_at: Option<Timestamp>,
}

/// A branch or tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefEntry {
    /// The name text.
    pub name: String,
    /// The hash text.
    pub hash: String,
}

/// Branches and tags.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refs {
    /// The branch git `HEAD` points to. `None` for an empty repository.
    pub default_branch: Option<String>,
    /// The branches entries in order.
    pub branches: Vec<RefEntry>,
    /// The tags entries in order.
    pub tags: Vec<RefEntry>,
}

/// What kind of thing a folder entry is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeEntryType {
    /// Chooses the tree option.
    Tree,
    /// Chooses the blob option.
    #[default]
    Blob,
    /// Chooses the symlink option.
    Symlink,
    /// Chooses the gitlink option.
    Gitlink,
    /// Chooses the exec option.
    Exec,
}

impl TreeEntryType {
    /// Returns the str form of the TreeEntryType.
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
    /// The name text.
    pub name: String,
    /// The kind of the TreeEntry.
    pub kind: TreeEntryType,
    /// The hash, when the TreeEntry sets it.
    pub hash: Option<String>,
    /// The mode, when the TreeEntry sets it.
    pub mode: Option<String>,
}

/// The wrapper a loader puts around a file's text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileContents {
    /// The contents text.
    pub contents: String,
}

/// A file's contents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileData {
    /// Path from the repository root.
    pub path: String,
    /// Complete decoded UTF-8 text, empty for binary files.
    pub file: FileContents,
    /// Whether the FileData uses is binary.
    pub is_binary: bool,
    /// Size in bytes. Supply this and `line_count` to skip measuring.
    pub size: Option<u64>,
    /// The line count, when the FileData sets it.
    pub line_count: Option<usize>,
    /// Where the raw bytes can be fetched, for previews and Download.
    pub url: Option<String>,
}

/// How a commit changed a file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChangeStatus {
    /// Chooses the added option.
    #[default]
    Added,
    /// Chooses the modified option.
    Modified,
    /// Chooses the deleted option.
    Deleted,
    /// Chooses the renamed option.
    Renamed,
}

impl ChangeStatus {
    /// Returns the str form of the ChangeStatus.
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
    /// The path text.
    pub path: String,
    /// The old path, when the ChangedFile sets it.
    pub old_path: Option<String>,
    /// The status of the ChangedFile.
    pub status: ChangeStatus,
}

/// One commit and, when available, every file it changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommitDetail {
    /// The commit of the CommitDetail.
    pub commit: Commit,
    /// The first parent's hash.
    pub parent: Option<String>,
    /// All changed files. `None` when too many files changed to enumerate.
    pub files: Option<Vec<ChangedFile>>,
    /// The parent is not stored (a shallow import).
    pub parent_missing: bool,
    /// Limits left out some changed files.
    pub truncated: bool,
    /// The omitted files, when the CommitDetail sets it.
    pub omitted_files: Option<usize>,
}

/// What kind of diff a file has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffFileKind {
    /// Chooses the text option.
    #[default]
    Text,
    /// Chooses the binary option.
    Binary,
    /// Chooses the too large option.
    TooLarge,
}

/// One side of a diffed file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffFileContents {
    /// The contents text.
    pub contents: String,
    /// The name, when the DiffFileContents sets it.
    pub name: Option<String>,
    /// The cache key, when the DiffFileContents sets it.
    pub cache_key: Option<String>,
    /// The lang, when the DiffFileContents sets it.
    pub lang: Option<String>,
}

/// One file in a commit diff or compare result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffFile {
    /// The path text.
    pub path: String,
    /// The old path, when the DiffFile sets it.
    pub old_path: Option<String>,
    /// The status of the DiffFile.
    pub status: ChangeStatus,
    /// The kind of the DiffFile.
    pub kind: DiffFileKind,
    /// The additions value.
    pub additions: u32,
    /// The deletions value.
    pub deletions: u32,
    /// Standard unified diff patch string.
    pub patch: String,
    /// Full text of each side, when available.
    pub old_file: Option<DiffFileContents>,
    /// The new file, when the DiffFile sets it.
    pub new_file: Option<DiffFileContents>,
    /// The old hash, when the DiffFile sets it.
    pub old_hash: Option<String>,
    /// The new hash, when the DiffFile sets it.
    pub new_hash: Option<String>,
    /// The old mode, when the DiffFile sets it.
    pub old_mode: Option<String>,
    /// The new mode, when the DiffFile sets it.
    pub new_mode: Option<String>,
    /// Whether the DiffFile uses is binary.
    pub is_binary: bool,
    /// The diff fell back to a coarse delete and insert hunk.
    pub approximate: bool,
}

/// Totals over a diff.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffStats {
    /// The files changed value.
    pub files_changed: usize,
    /// The additions value.
    pub additions: u32,
    /// The deletions value.
    pub deletions: u32,
}

/// One commit with full per-file diffs against its first parent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommitDiff {
    /// The commit of the CommitDiff.
    pub commit: Commit,
    /// The first parent's hash, or `None` for a root commit.
    pub parent: Option<String>,
    /// Whether the CommitDiff uses parent missing.
    pub parent_missing: bool,
    /// The files entries in order.
    pub files: Vec<DiffFile>,
    /// Whether the CommitDiff uses truncated.
    pub truncated: bool,
    /// The omitted files, when the CommitDiff sets it.
    pub omitted_files: Option<usize>,
    /// The stats, when the CommitDiff sets it.
    pub stats: Option<DiffStats>,
}

/// Diff between two revisions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompareDiff {
    /// The base of the CompareDiff.
    pub base: Commit,
    /// The head of the CompareDiff.
    pub head: Commit,
    /// The files entries in order.
    pub files: Vec<DiffFile>,
    /// Present in branch mode: the `git merge-base` commit.
    pub merge_base: Option<Commit>,
    /// Present in branch mode: tip commit of `base`.
    pub base_tip: Option<Commit>,
    /// Present in branch mode: commits only on `head`, oldest first.
    pub commits: Option<Vec<Commit>>,
    /// Whether the CompareDiff uses truncated.
    pub truncated: bool,
    /// The omitted files, when the CompareDiff sets it.
    pub omitted_files: Option<usize>,
    /// The stats, when the CompareDiff sets it.
    pub stats: Option<DiffStats>,
}

/// How a diff lays out its lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffMode {
    /// Chooses the unified option.
    Unified,
    /// Chooses the split option.
    #[default]
    Split,
}

impl DiffMode {
    /// Returns the str form of the DiffMode.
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
    /// The path text.
    pub path: String,
    /// The old path, when the RenderDiffInput sets it.
    pub old_path: Option<String>,
    /// The status of the RenderDiffInput.
    pub status: ChangeStatus,
    /// The kind of the RenderDiffInput.
    pub kind: DiffFileKind,
    /// The patch, when the RenderDiffInput sets it.
    pub patch: Option<String>,
    /// The old contents, when the RenderDiffInput sets it.
    pub old_contents: Option<String>,
    /// The new contents, when the RenderDiffInput sets it.
    pub new_contents: Option<String>,
    /// The old mode, when the RenderDiffInput sets it.
    pub old_mode: Option<String>,
    /// The new mode, when the RenderDiffInput sets it.
    pub new_mode: Option<String>,
    /// The additions, when the RenderDiffInput sets it.
    pub additions: Option<u32>,
    /// The deletions, when the RenderDiffInput sets it.
    pub deletions: Option<u32>,
    /// Whether the RenderDiffInput uses approximate.
    pub approximate: bool,
    /// The mode of the RenderDiffInput.
    pub mode: DiffMode,
}

/// What `compare` asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompareArgs {
    /// The namespace text.
    pub namespace: String,
    /// The repository text.
    pub repo: String,
    /// Base branch, tag or commit hash. Empty for the default branch.
    pub base: String,
    /// Head branch, tag or commit hash. Empty for the default branch.
    pub head: String,
    /// The mode of the CompareArgs.
    pub mode: CompareMode,
}

/// What the local code view gets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RenderCodeInput {
    /// Path from the repository root; its extension names the language.
    pub path: String,
    /// The contents text.
    pub contents: String,
    /// `contents` split into lines, without a trailing empty line.
    pub lines: Vec<String>,
    /// The file is long, so `contents` and `lines` hold only its start.
    pub truncated: bool,
}

/// Draws a custom file icon for a repository path. Return `None` to fall back to a matching preview icon or the built-in glyph.
pub type FileIconRenderer = Rc<dyn Fn(&str) -> Option<El>>;

/// Draws a file's diff lines instead of the built-in viewer. The block keeps drawing the file header.
pub type DiffRenderer = Rc<dyn Fn(&RenderDiffInput) -> El>;

/// What a token may do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenScope {
    /// Chooses the read option.
    #[default]
    Read,
    /// Chooses the write option.
    Write,
}

impl TokenScope {
    /// Returns the str form of the TokenScope.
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
    /// Chooses the active option.
    #[default]
    Active,
    /// Chooses the expired option.
    Expired,
    /// Chooses the revoked option.
    Revoked,
}

impl TokenState {
    /// Returns the str form of the TokenState.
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
    /// The ID text.
    pub id: String,
    /// The scope of the Token.
    pub scope: TokenScope,
    /// The state of the Token.
    pub state: TokenState,
    /// The created at of the Token.
    pub created_at: Timestamp,
    /// The expires at of the Token.
    pub expires_at: Timestamp,
}

/// A token just minted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewToken {
    /// The plaintext text.
    pub plaintext: String,
    /// The scope of the NewToken.
    pub scope: TokenScope,
    /// The expires at of the NewToken.
    pub expires_at: Timestamp,
}

/// The repository tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    /// Chooses the files option.
    #[default]
    Files,
    /// Chooses the commits option.
    Commits,
    /// Chooses the tokens option.
    Tokens,
    /// Chooses the compare option.
    Compare,
}

impl Tab {
    /// Returns the str form of the Tab.
    pub fn as_str(&self) -> &'static str {
        match self {
            Tab::Files => "files",
            Tab::Commits => "commits",
            Tab::Tokens => "tokens",
            Tab::Compare => "compare",
        }
    }

    /// Configures the parse of the Tab.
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
    /// The repository text.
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
    /// The compare mode of the RepoLocation.
    pub compare_mode: CompareMode,
}

impl RepoLocation {
    /// The repository root on the files tab, at the default branch.
    pub fn new(repo: impl Into<String>) -> RepoLocation {
        RepoLocation { repo: repo.into(), ..RepoLocation::default() }
    }

    /// Sets the namespace of the RepoLocation.
    pub fn namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = Some(namespace.into());
        self
    }

    /// Sets the tab of the RepoLocation.
    pub fn tab(mut self, tab: Tab) -> Self {
        self.tab = tab;
        self
    }

    /// Sets the Git ref of the RepoLocation.
    pub fn git_ref(mut self, git_ref: impl Into<String>) -> Self {
        self.git_ref = git_ref.into();
        self
    }

    /// Sets the path of the RepoLocation.
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }

    /// Sets the file of the RepoLocation.
    pub fn file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    /// Sets the plain of the RepoLocation.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    /// Sets the commit of the RepoLocation.
    pub fn commit(mut self, commit: impl Into<String>) -> Self {
        self.commit = Some(commit.into());
        self
    }

    /// Sets the base of the RepoLocation.
    pub fn base(mut self, base: impl Into<String>) -> Self {
        self.base = base.into();
        self
    }

    /// Sets the head of the RepoLocation.
    pub fn head(mut self, head: impl Into<String>) -> Self {
        self.head = head.into();
        self
    }

    /// Sets the compare mode of the RepoLocation.
    pub fn compare_mode(mut self, mode: CompareMode) -> Self {
        self.compare_mode = mode;
        self
    }
}

/// Whether a new repository starts empty or imports a remote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CreateMode {
    /// Chooses the empty option.
    #[default]
    Empty,
    /// Chooses the import option.
    Import,
}

impl CreateMode {
    /// Returns the str form of the CreateMode.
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
    /// The namespace, when the CreateLocation sets it.
    pub namespace: Option<String>,
}

/// A place in the block, or `None` for the repository list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    /// Chooses the repository option.
    Repo(RepoLocation),
    /// Chooses the create option.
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
    /// Configures the repository of the Location.
    pub fn repo(&self) -> Option<&RepoLocation> {
        match self {
            Location::Repo(location) => Some(location),
            Location::Create(_) => None,
        }
    }

    /// Configures the repository mut of the Location.
    pub fn repo_mut(&mut self) -> Option<&mut RepoLocation> {
        match self {
            Location::Repo(location) => Some(location),
            Location::Create(_) => None,
        }
    }

    /// Configures the namespace of the Location.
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
    /// The namespace text.
    pub namespace: String,
    /// The repository text.
    pub repo: String,
}

/// What the create form submits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreateRepoInput {
    /// The mode of the CreateRepoInput.
    pub mode: CreateMode,
    /// The namespace text.
    pub namespace: String,
    /// The name text.
    pub name: String,
    /// The description, when the CreateRepoInput sets it.
    pub description: Option<String>,
    /// Import only.
    pub url: Option<String>,
    /// Import only.
    pub branch: Option<String>,
}

/// How the block shows a commit author.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Author {
    /// The name, when the Author sets it.
    pub name: Option<String>,
    /// The avatar URL, when the Author sets it.
    pub avatar_url: Option<String>,
    /// The agent, when the Author sets it.
    pub agent: Option<bool>,
    /// The href, when the Author sets it.
    pub href: Option<String>,
}

/// An author as the block shows them, every field filled in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownAuthor {
    /// The name text.
    pub name: String,
    /// The avatar URL, when the ShownAuthor sets it.
    pub avatar_url: Option<String>,
    /// Whether the ShownAuthor uses agent.
    pub agent: bool,
    /// The href, when the ShownAuthor sets it.
    pub href: Option<String>,
}

/// Answers from `getAuthor` and `loadAuthors`, keyed by lowercased email.
#[derive(Clone, Debug, Default)]
pub struct AuthorDirectory {
    /// The direct of the AuthorDirectory.
    pub direct: BTreeMap<String, Option<Author>>,
    /// The loaded of the AuthorDirectory.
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
    /// The repository of the CloneInput.
    pub repo: Repo,
    /// The remote text.
    pub remote: String,
    /// The namespace, when the CloneInput sets it.
    pub namespace: Option<String>,
    /// The token, when the CloneInput sets it.
    pub token: Option<NewToken>,
}

/// The clone popover's command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloneCommands {
    /// The Git text.
    pub git: String,
}

/// One page of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page<T> {
    /// The items entries in order.
    pub items: Vec<T>,
    /// The cursor, when the Page sets it.
    pub cursor: Option<String>,
    /// Whether the Page uses has more.
    pub has_more: bool,
    /// Some items could not be read. Retry without a cursor.
    pub partial: bool,
    /// The total count, when the Page sets it.
    pub total_count: Option<usize>,
}

impl<T> Default for Page<T> {
    fn default() -> Page<T> {
        Page { items: Vec::new(), cursor: None, has_more: false, partial: false, total_count: None }
    }
}

impl<T> Page<T> {
    /// Creates a new Page.
    pub fn new(items: Vec<T>) -> Page<T> {
        Page { items, ..Page::default() }
    }

    /// Returns whether the Page has more.
    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = has_more;
        self
    }

    /// Sets the total count of the Page.
    pub fn total_count(mut self, total: usize) -> Self {
        self.total_count = Some(total);
        self
    }

    /// Sets the partial of the Page.
    pub fn partial(mut self, partial: bool) -> Self {
        self.partial = partial;
        self
    }
}

/// The four states a view can show for a resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceStatus {
    /// Chooses the loading option.
    Loading,
    /// Chooses the error option.
    Error,
    /// Chooses the empty option.
    Empty,
    /// Chooses the ready option.
    Ready,
}

/// A loaded resource, with room for a failed reload while old data stays on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource<T> {
    /// The data, when the Resource sets it.
    pub data: Option<T>,
    /// The error, when the Resource sets it.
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
    /// Configures the loading of the Resource.
    pub fn loading() -> Resource<T> {
        Resource { data: None, error: None, fetching: false }
    }

    /// Configures the ready of the Resource.
    pub fn ready(data: T) -> Resource<T> {
        Resource { data: Some(data), error: None, fetching: false }
    }

    /// Configures the failed of the Resource.
    pub fn failed(error: ArtifactsError) -> Resource<T> {
        Resource { data: None, error: Some(error), fetching: false }
    }

    /// Old data plus a failed reload.
    pub fn stale(data: T, error: ArtifactsError) -> Resource<T> {
        Resource { data: Some(data), error: Some(error), fetching: false }
    }

    /// Sets the fetching of the Resource.
    pub fn fetching(mut self, fetching: bool) -> Self {
        self.fetching = fetching;
        self
    }

    /// Returns whether the Resource is loading.
    pub fn is_loading(&self) -> bool {
        self.data.is_none() && self.error.is_none()
    }

    /// Returns whether the Resource is ready.
    pub fn is_ready(&self) -> bool {
        self.data.is_some()
    }

    /// Configures the status of the Resource.
    pub fn status(&self, is_empty: impl Fn(&T) -> bool) -> ResourceStatus {
        if let Some(data) = &self.data {
            if is_empty(data) { ResourceStatus::Empty } else { ResourceStatus::Ready }
        } else if self.error.is_some() {
            ResourceStatus::Error
        } else {
            ResourceStatus::Loading
        }
    }

    /// Configures the map of the Resource.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Resource<U> {
        Resource { data: self.data.map(f), error: self.error, fetching: self.fetching }
    }
}

/// Whether a failed list request was the first page or a continuation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadFailure {
    /// Chooses the initial option.
    Initial,
    /// Chooses the more option.
    More,
}

/// A paginated list resource.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListResource<T> {
    /// The data, when the ListResource sets it.
    pub data: Option<Page<T>>,
    /// The error, when the ListResource sets it.
    pub error: Option<ArtifactsError>,
    /// The failed, when the ListResource sets it.
    pub failed: Option<LoadFailure>,
    /// Whether the ListResource uses fetching.
    pub fetching: bool,
}

impl<T> Default for ListResource<T> {
    fn default() -> ListResource<T> {
        ListResource::loading()
    }
}

impl<T> ListResource<T> {
    /// Configures the loading of the ListResource.
    pub fn loading() -> ListResource<T> {
        ListResource { data: None, error: None, failed: None, fetching: false }
    }

    /// Configures the ready of the ListResource.
    pub fn ready(page: Page<T>) -> ListResource<T> {
        ListResource { data: Some(page), error: None, failed: None, fetching: false }
    }

    /// Configures the failed of the ListResource.
    pub fn failed(error: ArtifactsError) -> ListResource<T> {
        ListResource { data: None, error: Some(error), failed: Some(LoadFailure::Initial), fetching: false }
    }

    /// Configures the stale of the ListResource.
    pub fn stale(page: Page<T>, error: ArtifactsError, failed: LoadFailure) -> ListResource<T> {
        ListResource { data: Some(page), error: Some(error), failed: Some(failed), fetching: false }
    }

    /// Sets the fetching of the ListResource.
    pub fn fetching(mut self, fetching: bool) -> Self {
        self.fetching = fetching;
        self
    }

    /// Configures the items of the ListResource.
    pub fn items(&self) -> &[T] {
        self.data.as_ref().map_or(&[], |page| page.items.as_slice())
    }

    /// Returns whether the ListResource is loading.
    pub fn is_loading(&self) -> bool {
        self.data.is_none() && self.error.is_none()
    }

    /// Configures the status of the ListResource.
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
    /// The repositories of the ArtifactsData.
    pub repos: ListResource<Repo>,
    /// The repository of the ArtifactsData.
    pub repo: Resource<Repo>,
    /// The refs of the ArtifactsData.
    pub refs: Resource<Refs>,
    /// The tree of the ArtifactsData.
    pub tree: Resource<Vec<TreeEntry>>,
    /// The file of the ArtifactsData.
    pub file: Resource<FileData>,
    /// The paths of the ArtifactsData.
    pub paths: Resource<Vec<String>>,
    /// Folders read one by one, for when `paths` failed.
    pub walk: FolderWalk,
    /// The commits of the ArtifactsData.
    pub commits: ListResource<Commit>,
    /// The commit of the ArtifactsData.
    pub commit: Resource<CommitDetail>,
    /// The commit diff of the ArtifactsData.
    pub commit_diff: Resource<CommitDiff>,
    /// The compare of the ArtifactsData.
    pub compare: Resource<CompareDiff>,
    /// The tokens of the ArtifactsData.
    pub tokens: ListResource<Token>,
    /// The authors of the ArtifactsData.
    pub authors: AuthorDirectory,
}

/// What the root enables, which namespaces it covers and what the app draws itself.
#[derive(Clone)]
pub struct ArtifactsOptions {
    /// The namespaces the viewer may read. Empty uses the server default.
    pub namespaces: Vec<String>,
    /// Whether the ArtifactsOptions uses allow write tokens.
    pub allow_write_tokens: bool,
    /// Whether the ArtifactsOptions uses filter tree on search.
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
    /// Draws an icon for a repository path across the tree, finder, headers and diffs. Return `None` to fall back to a preview icon or the built-in glyph.
    pub render_file_icon: Option<FileIconRenderer>,
    /// Draws a file's diff lines instead of the built-in viewer. The block keeps the file header.
    pub render_diff: Option<DiffRenderer>,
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
