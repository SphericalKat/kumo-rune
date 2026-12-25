//! Location formatting, paths, time, bytes, fuzzy search and clone commands.

use std::collections::{HashMap, HashSet};
use std::net::Ipv6Addr;
use std::time::{SystemTime, UNIX_EPOCH};

use super::types::{
    ArtifactsError, CloneCommands, CloneInput, CompareMode, CreateLocation, CreateMode, ErrorCode, FileData, Location,
    Refs, Repo, RepoLocation, Tab, Timestamp, TreeEntry, TreeEntryType,
};

/// A location with every field filled in, as the parts read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolvedLocation {
    /// With several namespaces: the repository's namespace.
    pub namespace: Option<String>,
    pub repo: String,
    pub tab: Tab,
    pub git_ref: String,
    pub path: String,
    pub file: Option<String>,
    /// The open file shows its Code instead of its Preview.
    pub plain: bool,
    pub commit: Option<String>,
    /// Compare tab only: the base revision, empty for the default branch.
    pub base: Option<String>,
    /// Compare tab only: the head revision, empty for the default branch.
    pub head: Option<String>,
    /// Compare tab only.
    pub compare_mode: Option<CompareMode>,
}

/// Fills in a location's defaults: the files tab, the default branch, the root folder.
pub fn resolve_location(location: &RepoLocation) -> ResolvedLocation {
    let tab = location.tab;
    let file = if tab == Tab::Files { location.file.clone() } else { None };
    let has_file = file.as_deref().is_some_and(|name| !name.is_empty());
    let path = if tab != Tab::Files {
        String::new()
    } else if has_file {
        parent_path(file.as_deref().unwrap_or_default())
    } else {
        location.path.clone()
    };
    let plain = has_file && location.plain;
    let commit = if tab == Tab::Commits { location.commit.clone() } else { None };
    let (base, head, compare_mode) = if tab == Tab::Compare {
        (
            Some(location.base.clone()),
            Some(location.head.clone()),
            Some(match location.compare_mode {
                CompareMode::Commit => CompareMode::Commit,
                CompareMode::Branch => CompareMode::Branch,
            }),
        )
    } else {
        (None, None, None)
    };
    ResolvedLocation {
        namespace: location.namespace.clone(),
        repo: location.repo.clone(),
        tab,
        git_ref: location.git_ref.clone(),
        path,
        file,
        plain,
        commit,
        base,
        head,
        compare_mode,
    }
}

/// True for the create form's location.
pub fn is_create_location(location: Option<&Location>) -> bool {
    matches!(location, Some(Location::Create(_)))
}

/// A location as a query string, for a URL fragment or search params.
///
/// `None` (the list) is `""`.
pub fn format_location(location: Option<&Location>) -> String {
    let Some(location) = location else {
        return String::new();
    };
    let namespace = location.namespace().filter(|ns| !ns.is_empty());
    let ns = namespace.map(|ns| format!("ns={}&", encode(ns))).unwrap_or_default();
    if let Location::Create(location) = location {
        return if location.mode == Some(CreateMode::Import) {
            format!("{ns}view=create&mode=import")
        } else {
            format!("{ns}view=create")
        };
    }
    let resolved = resolve_location(location.repo().expect("repo location"));
    let mut parts = vec![format!("{ns}repo={}", encode(&resolved.repo))];
    if !resolved.git_ref.is_empty() {
        parts.push(format!("ref={}", encode(&resolved.git_ref)));
    }
    if resolved.tab == Tab::Files {
        if let Some(file) = resolved.file.as_deref().filter(|file| !file.is_empty()) {
            parts.push(format!("file={}", encode(file)));
            if resolved.plain {
                parts.push("plain=1".into());
            }
        } else if !resolved.path.is_empty() {
            parts.push(format!("dir={}", encode(&resolved.path)));
        }
    } else {
        parts.push(format!("tab={}", resolved.tab.as_str()));
        if let Some(commit) = resolved.commit.as_deref().filter(|commit| !commit.is_empty()) {
            parts.push(format!("commit={}", encode(commit)));
        }
        if let Some(base) = resolved.base.as_deref().filter(|base| !base.is_empty()) {
            parts.push(format!("base={}", encode(base)));
        }
        if let Some(head) = resolved.head.as_deref().filter(|head| !head.is_empty()) {
            parts.push(format!("head={}", encode(head)));
        }
        if resolved.compare_mode == Some(CompareMode::Commit) {
            parts.push("mode=commit".into());
        }
    }
    parts.join("&")
}

/// Reads what [`format_location`] wrote, with or without a leading `#` or `?`.
pub fn parse_location(query: &str) -> Option<Location> {
    let query = query.strip_prefix(['#', '?']).unwrap_or(query);
    let params = parse_query(query);
    let get = |key: &str| params.get(key).map(String::as_str);
    let namespace = get("ns").filter(|value| !value.is_empty()).map(str::to_owned);
    if get("view") == Some("create") {
        return Some(Location::Create(CreateLocation {
            mode: (get("mode") == Some("import")).then_some(CreateMode::Import),
            namespace,
        }));
    }
    let repo = get("repo").filter(|repo| !repo.is_empty())?;
    let tab = match get("tab") {
        Some("commits") => Tab::Commits,
        Some("tokens") => Tab::Tokens,
        Some("compare") => Tab::Compare,
        _ => Tab::Files,
    };
    let location = RepoLocation {
        namespace,
        repo: repo.to_owned(),
        tab,
        git_ref: get("ref").unwrap_or("").to_owned(),
        path: get("dir").unwrap_or("").to_owned(),
        file: get("file").filter(|file| !file.is_empty()).map(str::to_owned),
        plain: get("plain") == Some("1"),
        commit: get("commit").filter(|commit| !commit.is_empty()).map(str::to_owned),
        base: get("base").unwrap_or("").to_owned(),
        head: get("head").unwrap_or("").to_owned(),
        compare_mode: if get("mode") == Some("commit") { CompareMode::Commit } else { CompareMode::Branch },
    };
    let resolved = resolve_location(&location);
    Some(Location::Repo(RepoLocation {
        namespace: resolved.namespace,
        repo: resolved.repo,
        tab: resolved.tab,
        git_ref: resolved.git_ref,
        path: resolved.path,
        file: resolved.file,
        plain: resolved.plain,
        commit: resolved.commit,
        base: resolved.base.unwrap_or_default(),
        head: resolved.head.unwrap_or_default(),
        compare_mode: resolved.compare_mode.unwrap_or_default(),
    }))
}

/// True when two locations show the same place.
pub fn same_location(a: Option<&Location>, b: Option<&Location>) -> bool {
    format_location(a) == format_location(b)
}

pub fn parent_path(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((parent, _)) => parent.to_owned(),
        None => String::new(),
    }
}

pub fn join_path(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") }
}

pub fn base_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or_default().to_owned()
}

pub fn is_readme(name: &str) -> bool {
    matches!(name.to_lowercase().as_str(), "readme" | "readme.md" | "readme.markdown" | "readme.txt")
}

/// The first README in this folder, if present.
pub fn find_readme(entries: &[TreeEntry]) -> Option<&TreeEntry> {
    entries.iter().find(|entry| entry.kind == TreeEntryType::Blob && is_readme(&entry.name))
}

/// Text split into lines, without the empty line a trailing newline adds.
pub fn split_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    if lines.len() > 1 && lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

/// Matches [`split_lines`] without allocating an array for every line of a large file.
pub fn count_lines(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut count = 1;
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' && index < bytes.len() - 1 {
            count += 1;
        }
    }
    count
}

/// ISO 8601 or Unix seconds, as milliseconds.
pub fn to_millis(time: &Timestamp) -> Option<i64> {
    time.millis()
}

/// The current time in Unix milliseconds.
pub fn now_millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|time| time.as_millis() as i64).unwrap_or(0)
}

/// How long ago a time was, in words. `now` is in Unix milliseconds.
pub fn time_ago(time: &Timestamp, now: i64) -> String {
    match to_millis(time) {
        Some(ms) => time_ago_ms(ms, now),
        None => String::new(),
    }
}

/// How long ago a time in Unix milliseconds was, in words.
pub fn time_ago_ms(ms: i64, now: i64) -> String {
    let diff = now as f64 - ms as f64;
    let rounded = (diff / 1000.0 + 0.5).floor();
    let seconds = rounded.max(0.0);
    if seconds < 45.0 {
        return "just now".into();
    }
    let units = [(60.0, "minute"), (3600.0, "hour"), (86400.0, "day"), (2592000.0, "month"), (31536000.0, "year")];
    let mut label = String::new();
    for (size, unit) in units {
        if seconds >= size * 0.75 {
            let n = ((seconds / size) + 0.5).floor().max(1.0) as i64;
            label = format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
        }
    }
    label
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    }
}

pub fn short_hash(hash: &str) -> String {
    hash.chars().take(7).collect()
}

/// A ref for display: commit hashes shortened, names as they are.
pub fn ref_label(git_ref: &str) -> String {
    let is_full_hash = git_ref.len() == 40 && git_ref.bytes().all(|byte| byte.is_ascii_hexdigit());
    if is_full_hash {
        short_hash(git_ref)
    } else {
        git_ref.strip_prefix("refs/heads/").or_else(|| git_ref.strip_prefix("refs/tags/")).unwrap_or(git_ref).to_owned()
    }
}

/// The first line of a commit message; `(no message)` when it is empty.
pub fn subject(message: &str) -> String {
    subject_or(message, "(no message)")
}

/// The first line of a commit message, or `fallback` when it is empty.
pub fn subject_or(message: &str, fallback: &str) -> String {
    let first = message.split('\n').next().unwrap_or_default();
    if first.is_empty() { fallback.to_owned() } else { first.to_owned() }
}

/// A commit message without its first line.
pub fn message_body(message: &str) -> String {
    message.split('\n').skip(1).collect::<Vec<_>>().join("\n").trim().to_owned()
}

/// POSIX shell single quotes: nothing inside is expanded.
pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// `remote` when it is an HTTPS URL, else `None`: it goes into commands people paste into a shell.
pub fn https_remote(remote: Option<&str>) -> Option<String> {
    let remote = remote?;
    if remote.is_empty() || !has_https_scheme(remote) {
        return None;
    }
    let rest = &remote[8..];
    let first = rest.chars().next()?;
    if matches!(first, '/' | '?' | '#') {
        return None;
    }
    if remote.chars().any(|character| character == '\\' || character.is_whitespace() || character == '\u{feff}') {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return None;
    }
    let (userinfo, host_port) = match authority.rsplit_once('@') {
        Some((userinfo, host_port)) => (Some(userinfo), host_port),
        None => (None, authority),
    };
    if userinfo.is_some_and(|userinfo| !userinfo.is_empty()) {
        return None;
    }
    parse_authority(host_port)?;
    Some(remote.to_owned())
}

/// The default clone command. With a token, `git` puts it in a one-off header
/// scoped to the remote's host; without one it reads `$ARTIFACTS_TOKEN`.
pub fn default_clone_commands(input: &CloneInput) -> CloneCommands {
    let origin = https_origin(&input.remote).unwrap_or_default();
    let header = match &input.token {
        Some(token) => shell_quote(&format!("http.{origin}/.extraHeader=Authorization: Bearer {}", token.plaintext)),
        None => format!(
            "{}\"$ARTIFACTS_TOKEN\"",
            shell_quote(&format!("http.{origin}/.extraHeader=Authorization: Bearer "))
        ),
    };
    CloneCommands { git: format!("git -c {header} clone {}", shell_quote(&input.remote)) }
}

/// Highlight literal words and the letters that matched a filename abbreviation.
pub fn match_positions(text: &str, query: &str, fuzzy: bool) -> HashSet<usize> {
    let lower: Vec<char> = text.to_lowercase().chars().collect();
    let mut result = HashSet::new();
    for word in query.to_lowercase().split_whitespace() {
        let word: Vec<char> = word.chars().collect();
        if word.is_empty() {
            continue;
        }
        if let Some(start) = lower.windows(word.len()).position(|window| window == word.as_slice()) {
            for index in start..start + word.len() {
                result.insert(index);
            }
        } else if fuzzy {
            subsequence(&lower, &word, Some(&mut result));
        }
    }
    result
}

/// Exact filenames and literal matches outrank abbreviations. Recency breaks ties.
pub fn find_paths(paths: &[String], query: &str, recent: &[String]) -> Vec<String> {
    let words: Vec<String> = query.trim().to_lowercase().split_whitespace().map(str::to_owned).collect();
    let Some(first) = words.first() else {
        return Vec::new();
    };
    let mut matches: Vec<(&String, i32, usize)> = Vec::new();
    for path in paths {
        let lower = path.to_lowercase();
        let name = base_name(&lower);
        let name_chars: Vec<char> = name.chars().collect();
        let mut rank = if name == *first {
            0
        } else if name.starts_with(first.as_str()) {
            1
        } else {
            2
        };
        for word in &words {
            if name.contains(word.as_str()) {
                continue;
            }
            if lower.contains(word.as_str()) {
                rank = rank.max(3);
            } else if subsequence(&name_chars, &word.chars().collect::<Vec<_>>(), None) {
                rank = 4;
            } else {
                rank = -1;
                break;
            }
        }
        if rank < 0 {
            continue;
        }
        let recent_index = recent.iter().position(|item| item == path).unwrap_or(recent.len());
        matches.push((path, rank, recent_index));
    }
    matches.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then_with(|| a.2.cmp(&b.2))
            .then_with(|| a.0.chars().count().cmp(&b.0.chars().count()))
            .then_with(|| a.0.cmp(b.0))
    });
    matches.into_iter().map(|(path, _, _)| path.clone()).collect()
}

/// A fuzzy token matches in order, within one filename. Folder terms stay literal.
fn subsequence(name: &[char], word: &[char], positions: Option<&mut HashSet<usize>>) -> bool {
    if word.len() < 2 {
        return false;
    }
    let mut at: isize = -1;
    for &character in word {
        let found = name.iter().enumerate().skip((at + 1) as usize).find(|&(_, &item)| item == character);
        let Some((index, _)) = found else {
            return false;
        };
        at = index as isize;
    }
    if let Some(positions) = positions {
        for &character in word.iter().rev() {
            let found = name.iter().enumerate().take(at as usize + 1).rev().find(|&(_, &item)| item == character);
            let Some((index, _)) = found else {
                return false;
            };
            positions.insert(index);
            at = index as isize - 1;
        }
    }
    true
}

/// The pattern for repository names, for documentation and messages.
pub const NAME_PATTERN: &str = r"^[A-Za-z0-9][A-Za-z0-9._-]*$";

/// True when `name` matches [`NAME_PATTERN`]: a letter or digit, then letters,
/// digits, `.`, `_` or `-`.
pub fn valid_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphanumeric())
        && characters.all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'))
}

/// The API's limits (`maxLength` in `POST /repos` and `/fork`).
pub const NAME_MAX_LENGTH: usize = 256;
pub const DESCRIPTION_MAX_LENGTH: usize = 1024;

/// A path from the repository root, without the leading `/` some APIs add.
pub fn repo_path(path: &str) -> String {
    path.strip_prefix('/').unwrap_or(path).to_owned()
}

/// An unknown default branch stays unlabeled until confirmed.
pub fn resolve_default_branch(refs: Option<&Refs>, repo: Option<&Repo>) -> String {
    match refs {
        Some(refs) => refs.default_branch.clone().unwrap_or_default(),
        None => repo.and_then(|repo| repo.default_branch.clone()).unwrap_or_default(),
    }
}

/// The ref on screen by name; empty means the default branch.
pub fn resolve_current_ref(git_ref: &str, refs: Option<&Refs>, repo: Option<&Repo>) -> String {
    if git_ref.is_empty() { resolve_default_branch(refs, repo) } else { git_ref.to_owned() }
}

/// The derived repository display state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoState {
    pub default_branch: String,
    pub current_ref: String,
    pub is_empty_repo: bool,
    pub readme: Option<TreeEntry>,
    pub readme_path: Option<String>,
    pub open_file: Option<FileData>,
}

/// Derives display state from loaded values without depending on the request lifecycle.
pub fn derive_repo_state(
    location: Option<&ResolvedLocation>,
    refs: Option<&Refs>,
    repo: Option<&Repo>,
    readme: Option<&TreeEntry>,
    file: Option<&FileData>,
) -> RepoState {
    let is_empty_repo = location.is_some_and(|location| {
        location.git_ref.is_empty()
            && location.path.is_empty()
            && location.file.as_deref().is_none_or(str::is_empty)
            && refs.is_some_and(|refs| refs.default_branch.is_none())
    });
    let readme_path = match (location, readme) {
        (Some(location), Some(readme)) => Some(join_path(&location.path, &readme.name)),
        _ => None,
    };
    let open_file = location
        .and_then(|location| location.file.as_deref())
        .filter(|file| !file.is_empty())
        .and_then(|location_file| file.filter(|file| repo_path(&file.path) == location_file))
        .cloned();
    RepoState {
        default_branch: resolve_default_branch(refs, repo),
        current_ref: resolve_current_ref(location.map_or("", |location| location.git_ref.as_str()), refs, repo),
        is_empty_repo,
        readme: readme.cloned(),
        readme_path,
        open_file,
    }
}

/// Normalizes a loader failure into the block's error shape.
///
/// `name` is the loader error's class name, `code` its raw code, and `status`
/// its HTTP status.
pub fn to_error(message: &str, name: Option<&str>, code: Option<&str>, status: Option<u16>) -> ArtifactsError {
    let is_quota = code.is_some_and(|code| matches!(code, "10307" | "10308" | "10309"));
    let error_code = match name {
        Some("ArtifactsRefNotFoundError") => Some(ErrorCode::RefNotFound),
        Some("ArtifactsIsDirectoryError") => Some(ErrorCode::IsDirectory),
        Some("ArtifactsNotFoundError") => Some(ErrorCode::NotFound),
        _ if status == Some(403) && !is_quota => Some(ErrorCode::Forbidden),
        _ => match code {
            Some("") => Some(ErrorCode::Other(String::new())),
            code => code.and_then(ErrorCode::parse),
        },
    };
    let message = if is_quota { message.trim().to_owned() } else { message.to_owned() };
    let status = (status == Some(413) || (is_quota && status.is_some())).then_some(status).flatten();
    ArtifactsError { message, code: error_code, status }
}

/// Percent-encodes a value but leaves `/` readable.
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_ascii_alphanumeric()
            || matches!(character, '-' | '_' | '.' | '!' | '~' | '*' | '\'' | '(' | ')')
        {
            out.push(character);
        } else if character == '/' {
            out.push('/');
        } else {
            let mut buffer = [0u8; 4];
            for byte in character.encode_utf8(&mut buffer).bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

/// Reads a query string the way `URLSearchParams` does, keeping the first value of each key.
fn parse_query(query: &str) -> HashMap<String, String> {
    let mut params = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = decode_query(key);
        params.entry(key).or_insert_with(|| decode_query(value));
    }
    params
}

fn decode_query(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let high = hex_value(bytes[index + 1]);
                let low = hex_value(bytes[index + 2]);
                match (high, low) {
                    (Some(high), Some(low)) => {
                        out.push(high << 4 | low);
                        index += 3;
                    }
                    _ => {
                        out.push(b'%');
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn has_https_scheme(value: &str) -> bool {
    value.len() >= 8 && value.as_bytes()[..8].eq_ignore_ascii_case(b"https://")
}

/// Validates an authority (`host[:port]`) and returns its normalized origin host.
fn parse_authority(authority: &str) -> Option<String> {
    if authority.is_empty() {
        return None;
    }
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let end = rest.find(']')?;
        let address: Ipv6Addr = rest[..end].parse().ok()?;
        let after = &rest[end + 1..];
        let port = if after.is_empty() { None } else { Some(after.strip_prefix(':')?) };
        (format!("[{}]", format_ipv6(address)), port)
    } else {
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) => {
                if host.contains(':') {
                    return None;
                }
                (host, Some(port))
            }
            None => (authority, None),
        };
        if host.is_empty() {
            return None;
        }
        let decoded = decode_host(host)?;
        if decoded.is_empty() || decoded.chars().any(forbidden_host_char) {
            return None;
        }
        (domain_to_ascii(&decoded)?, port)
    };
    let port_number = match port {
        None => None,
        Some("") => Some(None),
        Some(port) => {
            if !port.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            let number: u32 = port.parse().ok()?;
            if number > 65_535 {
                return None;
            }
            Some(Some(number))
        }
    };
    let port_suffix = match port_number {
        Some(Some(number)) if number != 443 => format!(":{number}"),
        _ => String::new(),
    };
    Some(format!("{host}{port_suffix}"))
}

/// Decodes percent escapes in a host the way the URL parser does.
fn decode_host(host: &str) -> Option<String> {
    let bytes = host.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = hex_value(*bytes.get(index + 1)?)?;
            let low = hex_value(*bytes.get(index + 2)?)?;
            out.push(high << 4 | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn forbidden_host_char(character: char) -> bool {
    character.is_control()
        || character.is_whitespace()
        || matches!(character, '\\' | '#' | '/' | ':' | '<' | '>' | '?' | '@' | '[' | ']' | '^' | '|' | '%')
}

/// Formats an IPv6 address as the URL standard does: lowercase hex groups,
/// with the longest run of zero groups replaced by `::`.
fn format_ipv6(address: Ipv6Addr) -> String {
    let pieces = address.segments();
    let mut best_start = 0;
    let mut best_len = 0;
    let mut index = 0;
    while index < 8 {
        if pieces[index] == 0 {
            let start = index;
            while index < 8 && pieces[index] == 0 {
                index += 1;
            }
            let length = index - start;
            if length > best_len {
                best_start = start;
                best_len = length;
            }
        } else {
            index += 1;
        }
    }
    let compress = (best_len > 1).then_some((best_start, best_len));
    let mut out = String::new();
    let mut index = 0;
    while index < 8 {
        if let Some((start, length)) = compress
            && index == start
        {
            out.push_str("::");
            index += length;
            continue;
        }
        if index > 0 && !out.ends_with(':') {
            out.push(':');
        }
        out.push_str(&format!("{:x}", pieces[index]));
        index += 1;
    }
    out
}

/// Lowercases a host and converts non-ASCII labels to punycode.
fn domain_to_ascii(host: &str) -> Option<String> {
    let lower = host.to_lowercase();
    let mut labels = Vec::new();
    for label in lower.split('.') {
        if label.is_ascii() {
            labels.push(label.to_owned());
        } else {
            labels.push(format!("xn--{}", punycode_encode(label)?));
        }
    }
    Some(labels.join("."))
}

/// Encodes one Unicode label with RFC 3492 punycode.
fn punycode_encode(label: &str) -> Option<String> {
    const BASE: u32 = 36;
    const TMIN: u32 = 1;
    const TMAX: u32 = 26;
    const INITIAL_BIAS: u32 = 72;
    const INITIAL_N: u32 = 128;

    let input: Vec<u32> = label.chars().map(u32::from).collect();
    let mut output = String::new();
    let basic = input.iter().filter(|&&code| code < 128).count() as u32;
    for &code in &input {
        if code < 128 {
            output.push(char::from_u32(code)?);
        }
    }
    if basic > 0 {
        output.push('-');
    }
    let mut handled = basic;
    let mut n = INITIAL_N;
    let mut delta: u32 = 0;
    let mut bias = INITIAL_BIAS;
    while handled < input.len() as u32 {
        let m = input.iter().copied().filter(|&code| code >= n).min()?;
        delta = delta.checked_add((m - n).checked_mul(handled + 1)?)?;
        n = m;
        for &code in &input {
            if code < n {
                delta = delta.checked_add(1)?;
            } else if code == n {
                let mut q = delta;
                let mut k = BASE;
                loop {
                    let threshold = if k <= bias {
                        TMIN
                    } else if k >= bias + TMAX {
                        TMAX
                    } else {
                        k - bias
                    };
                    if q < threshold {
                        break;
                    }
                    output.push(encode_digit(threshold + (q - threshold) % (BASE - threshold)));
                    q = (q - threshold) / (BASE - threshold);
                    k += BASE;
                }
                output.push(encode_digit(q));
                bias = adapt_bias(delta, handled + 1, handled == basic);
                delta = 0;
                handled += 1;
            }
        }
        delta = delta.checked_add(1)?;
        n = n.checked_add(1)?;
    }
    Some(output)
}

fn encode_digit(digit: u32) -> char {
    if digit < 26 { char::from(b'a' + digit as u8) } else { char::from(b'0' + (digit - 26) as u8) }
}

fn adapt_bias(mut delta: u32, points: u32, first: bool) -> u32 {
    const BASE: u32 = 36;
    const TMIN: u32 = 1;
    const TMAX: u32 = 26;
    const SKEW: u32 = 38;
    const DAMP: u32 = 700;
    delta = if first { delta / DAMP } else { delta / 2 };
    delta += delta / points;
    let mut k = 0;
    while delta > ((BASE - TMIN) * TMAX) / 2 {
        delta /= BASE - TMIN;
        k += BASE;
    }
    k + (((BASE - TMIN + 1) * delta) / (delta + SKEW))
}

fn https_origin(remote: &str) -> Option<String> {
    if !has_https_scheme(remote) {
        return None;
    }
    let rest = &remote[8..];
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, host_port)| host_port);
    let host = parse_authority(host_port)?;
    Some(format!("https://{host}"))
}
