//! The Artifacts block: a browser for a repository.
//!
//! The app loads the data into [`ArtifactsData`] and keeps [`ArtifactsState`].
//! The parts in this module draw it. See `CONTRACT.md` in the worker folder
//! for the split and the source mapping.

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
mod repo_browser;
mod repo_list;
mod root;
mod shared;
pub mod state;
mod tokens;
pub mod types;
mod util;

pub use state::{ArtifactsState, CompareView, CreateForm, RepoDialog, ToolbarMode};
pub use types::*;
