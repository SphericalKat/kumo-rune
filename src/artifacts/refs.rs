//! Ref choices model for the branch and tag pickers.

use std::collections::HashSet;

use super::labels::Labels;
use super::types::{RefEntry, Refs, Repo};
use super::util::{ref_label, resolve_current_ref, resolve_default_branch};

/// What kind of revision a choice points to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RefChoiceKind {
    #[default]
    Branch,
    Tag,
    Commit,
}

impl RefChoiceKind {
    /// The kind as a lowercase string: `"branch"`, `"tag"` or `"commit"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            RefChoiceKind::Branch => "branch",
            RefChoiceKind::Tag => "tag",
            RefChoiceKind::Commit => "commit",
        }
    }
}

/// One choice in the ref picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefChoice {
    /// Unique key within the picker list (such as `branch:main`).
    pub key: String,
    /// Branch name, tag name, or commit hash to navigate to.
    pub git_ref: String,
    /// Display text (shortened commit hash or ref name).
    pub label: String,
    /// Localized label for the default branch.
    pub hint: Option<String>,
    /// The branch, tag or commit this choice points to.
    pub kind: RefChoiceKind,
    /// True when this choice is the currently open ref.
    pub current: bool,
}

/// The heading a group of choices appears under.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RefChoiceGroupKind {
    #[default]
    Branches,
    Tags,
    Commit,
}

impl RefChoiceGroupKind {
    /// The kind as a lowercase string: `"branches"`, `"tags"` or `"commit"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            RefChoiceGroupKind::Branches => "branches",
            RefChoiceGroupKind::Tags => "tags",
            RefChoiceGroupKind::Commit => "commit",
        }
    }
}

/// A group of choices under one heading.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefChoiceGroup {
    /// Whether this group lists branches, tags or a commit.
    pub kind: RefChoiceGroupKind,
    /// Group heading shown in both the desktop combobox and phone dialog.
    pub value: String,
    /// The choices in the group, in the order the picker shows them.
    pub items: Vec<RefChoice>,
}

/// The copy the ref picker needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefChoiceLabels {
    /// The heading of the branches group.
    pub branches: String,
    /// The heading of the tags group.
    pub tags: String,
    /// The heading of the current-commit group.
    pub commit_ref: String,
    /// The hint shown beside the default branch.
    pub default_branch: String,
}

impl From<&Labels> for RefChoiceLabels {
    fn from(labels: &Labels) -> RefChoiceLabels {
        RefChoiceLabels {
            branches: labels.branches.clone(),
            tags: labels.tags.clone(),
            commit_ref: labels.commit_ref.clone(),
            default_branch: labels.default_branch.clone(),
        }
    }
}

/// The values [`build_ref_choices`] reads.
#[derive(Clone, Copy, Debug)]
pub struct RefChoicesInput<'a> {
    /// The repository's branches and tags. Without them, the picker lists only the default branch when it has one.
    pub refs: Option<&'a Refs>,
    /// The repository, for its default branch when `refs` is absent.
    pub repo: Option<&'a Repo>,
    /// Current `location.ref` (empty means the default branch).
    pub git_ref: &'a str,
    /// The text the picker filters by. A name matches when it contains it, ignoring case.
    pub query: &'a str,
    /// The headings and hints the picker shows.
    pub labels: &'a RefChoiceLabels,
}

/// Everything a ref picker shows for one query.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefChoicesModel {
    /// The repository's default branch name. Empty when the data has none.
    pub default_branch: String,
    /// The ref the picker opens at, in full Git ref form when a branch and tag share a name. Empty when
    /// nothing resolves.
    pub current: String,
    /// The current ref as a choice, keyed `current:<ref>`. It is not part of `groups`.
    pub current_choice: RefChoice,
    /// The branch, tag and commit groups in display order. Groups without a matching choice are left out.
    pub groups: Vec<RefChoiceGroup>,
}

/// Maps a chosen ref to `location.ref` (empty represents the default branch).
pub fn ref_for_location(next: &str, default_branch: &str) -> String {
    if next == default_branch || next == format!("refs/heads/{default_branch}") {
        String::new()
    } else {
        next.to_owned()
    }
}

/// Filters the available branches, tags and current revision for both pickers.
///
/// The query itself is never a navigation target.
pub fn build_ref_choices(input: &RefChoicesInput) -> RefChoicesModel {
    let default_branch = resolve_default_branch(input.refs, input.repo);
    let requested = resolve_current_ref(input.git_ref, input.refs, input.repo);
    let branches: Vec<RefEntry> = match input.refs {
        Some(refs) if !refs.branches.is_empty() => refs.branches.clone(),
        _ if !default_branch.is_empty() => {
            vec![RefEntry { name: default_branch.clone(), hash: String::new() }]
        }
        _ => Vec::new(),
    };
    let tags: Vec<RefEntry> = input.refs.map(|refs| refs.tags.clone()).unwrap_or_default();
    // Keep ordinary URLs short. A colliding branch and tag need their full
    // Git ref names in routes, loader keys and picker selection.
    let heads: HashSet<&str> = branches.iter().map(|item| item.name.as_str()).collect();
    let tag_names: HashSet<&str> = tags.iter().map(|item| item.name.as_str()).collect();
    let branch_ref = |name: &str| {
        if tag_names.contains(name) { format!("refs/heads/{name}") } else { name.to_owned() }
    };
    let tag_ref = |name: &str| {
        if heads.contains(name) { format!("refs/tags/{name}") } else { name.to_owned() }
    };
    let current = if heads.contains(requested.as_str()) { branch_ref(&requested) } else { requested };
    let kind = if branches.iter().any(|item| branch_ref(&item.name) == current) {
        RefChoiceKind::Branch
    } else if tags.iter().any(|item| tag_ref(&item.name) == current) {
        RefChoiceKind::Tag
    } else {
        RefChoiceKind::Commit
    };

    let lower = input.query.trim().to_lowercase();
    let matches = |name: &str| lower.is_empty() || name.to_lowercase().contains(&lower);

    let branch_items: Vec<RefChoice> = branches
        .iter()
        .filter(|item| matches(&item.name))
        .map(|item| RefChoice {
            key: format!("branch:{}", item.name),
            git_ref: branch_ref(&item.name),
            label: ref_label(&item.name),
            hint: (item.name == default_branch).then(|| input.labels.default_branch.clone()),
            kind: RefChoiceKind::Branch,
            current: branch_ref(&item.name) == current,
        })
        .collect();

    let tag_items: Vec<RefChoice> = tags
        .iter()
        .filter(|item| matches(&item.name))
        .map(|item| RefChoice {
            key: format!("tag:{}", item.name),
            git_ref: tag_ref(&item.name),
            label: ref_label(&item.name),
            hint: None,
            kind: RefChoiceKind::Tag,
            current: tag_ref(&item.name) == current,
        })
        .collect();

    let mut groups = Vec::new();
    if !branch_items.is_empty() {
        groups.push(RefChoiceGroup {
            kind: RefChoiceGroupKind::Branches,
            value: input.labels.branches.clone(),
            items: branch_items,
        });
    }
    if !tag_items.is_empty() {
        groups.push(RefChoiceGroup {
            kind: RefChoiceGroupKind::Tags,
            value: input.labels.tags.clone(),
            items: tag_items,
        });
    }
    if !current.is_empty() && kind == RefChoiceKind::Commit && matches(&current) {
        groups.push(RefChoiceGroup {
            kind: RefChoiceGroupKind::Commit,
            value: input.labels.commit_ref.clone(),
            items: vec![RefChoice {
                key: format!("commit:{current}"),
                git_ref: current.clone(),
                label: ref_label(&current),
                hint: None,
                kind: RefChoiceKind::Commit,
                current: true,
            }],
        });
    }

    let current_choice = RefChoice {
        key: format!("current:{current}"),
        git_ref: current.clone(),
        label: ref_label(&current),
        hint: None,
        kind,
        current: true,
    };

    RefChoicesModel { default_branch, current, current_choice, groups }
}
