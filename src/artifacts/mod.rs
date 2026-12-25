//! The Artifacts block: a browser for a repository.
//!
//! The app loads the data into [`ArtifactsData`] and keeps [`ArtifactsState`].
//! The parts in this module draw it.

mod actions;
mod code;
mod commits;
mod compare;
mod diff;
mod diff_view;
mod file_tree;
mod files;
mod glyphs;
mod labels;
mod markdown;
mod previews;
mod refresh;
mod refs;
mod repo_browser;
mod repo_list;
mod root;
mod shared;
pub mod state;
mod tokens;
pub mod types;
mod util;

pub use crate::base::On;
pub use actions::{ArtifactsCloneButton, ArtifactsDeleteButton, ArtifactsForkButton};
pub use code::{ArtifactsPlainCode, artifacts_code};
pub use commits::AvatarPhotos;
pub use compare::ArtifactsCompare;
pub use diff::{compute_file_diff, format_unified_patch};
pub use diff_view::{
    ArtifactsDiff, ArtifactsDiffBrowser, ArtifactsDiffList, DiffViewState, ExpandDirection, Expansion,
};
pub use file_tree::{
    FileTree, FileTreeDensity, FileTreeIndex, FileTreeItem, FileTreePaths, FileTreeState,
    KUMO_FILE_TREE_DEFAULT_VARIANTS,
};
pub use labels::{FileStatusLabels, Labels, TokenStateLabels};
pub use markdown::ArtifactsMarkdown;
pub(crate) use previews::PatchMemory;
pub use previews::{
    ArtifactsPreview, ArtifactsPreviewMatch, Builtins, PreviewError, PreviewInput, PreviewNeeds, PreviewRender,
    PreviewState, PreviewTest, builtins, previews,
};
pub(crate) use refresh::ArtifactsRefresh;
pub use refs::{
    RefChoice, RefChoiceGroup, RefChoiceGroupKind, RefChoiceKind, RefChoiceLabels, RefChoicesInput, RefChoicesModel,
    build_ref_choices, ref_for_location,
};
pub use root::{Artifacts, ArtifactsRepoParts};
pub use state::{ActionResult, ArtifactsState, CompareView, CreateForm, RepoDialog, ToolbarMode};
pub use types::*;
pub use util::*;
