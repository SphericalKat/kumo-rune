//! Plain code view and language mapping.

use rune::{El, Span, TextStyle, col, el, row};

use super::markdown::plain_text;
use super::types::RenderCodeInput;
use crate::code::highlight_colors;
use crate::{CodeLang, Theme};

/// The viewer highlights at most this many lines. Longer files use the plain table.
pub const MAX_LINES: usize = 5000;

/// 12 on 20, Kumo's code size in the file viewer.
const CODE: TextStyle = TextStyle::new(12.0, 400.0).lh(20.0).mono();

/// The plain code table: line numbers, then the code.
pub struct ArtifactsPlainCode {
    lines: Vec<String>,
}

impl ArtifactsPlainCode {
    pub fn new(lines: impl IntoIterator<Item = impl Into<String>>) -> ArtifactsPlainCode {
        ArtifactsPlainCode { lines: lines.into_iter().map(Into::into).collect() }
    }

    pub fn build(self, k: &Theme) -> El {
        plain_table(&self.lines, k)
    }
}

/// The bundled language for a path's extension, or `None` when Kumo does not highlight it.
pub fn code_language(path: &str) -> Option<&'static str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = match name.rsplit_once('.') {
        Some((_, extension)) if !extension.is_empty() => extension.to_lowercase(),
        _ => return None,
    };
    let mapped = match extension.as_str() {
        "svg" | "htm" => "html",
        "geojson" | "webmanifest" => "json",
        "tf" | "tfvars" => "hcl",
        "patch" => "diff",
        other => other,
    };
    normalize_language(mapped)
}

/// Kumo's canonical language names and the aliases it accepts.
fn normalize_language(language: &str) -> Option<&'static str> {
    Some(match language {
        "javascript" => "javascript",
        "typescript" => "typescript",
        "jsx" => "jsx",
        "tsx" => "tsx",
        "json" => "json",
        "jsonc" => "jsonc",
        "html" => "html",
        "css" => "css",
        "python" => "python",
        "yaml" => "yaml",
        "markdown" => "markdown",
        "graphql" => "graphql",
        "sql" => "sql",
        "bash" => "bash",
        "shell" => "shell",
        "diff" => "diff",
        "hcl" => "hcl",
        "toml" => "toml",
        "js" | "cjs" | "mjs" => "javascript",
        "ts" | "cts" | "mts" => "typescript",
        "sh" | "zsh" => "bash",
        "yml" => "yaml",
        "py" => "python",
        "md" => "markdown",
        "gql" => "graphql",
        _ => return None,
    })
}

/// Draws `input` in the colours of its language, or plain when the language is unknown.
pub fn artifacts_code(input: &RenderCodeInput, k: &Theme) -> El {
    let Some(lang) = code_language(&input.path).and_then(CodeLang::from_name) else {
        return ArtifactsPlainCode::new(input.lines.clone()).build(k);
    };
    if input.lines.len() > MAX_LINES {
        return ArtifactsPlainCode::new(input.lines.clone()).build(k);
    }
    highlighted(strip_trailing_newline(&input.contents), lang, k)
}

fn strip_trailing_newline(code: &str) -> &str {
    let code = code.strip_suffix('\n').unwrap_or(code);
    code.strip_suffix('\r').unwrap_or(code)
}

fn plain_table(lines: &[String], k: &Theme) -> El {
    let digits = lines.len().max(1).to_string().len() as f32;
    let numbers = digits * 7.224_609_4 + 32.0;
    col().w_full().children(lines.iter().enumerate().map(|(index, line)| {
        row()
            .w_full()
            .items_start()
            .child(
                row()
                    .w(numbers)
                    .shrink()
                    .justify_end()
                    .pl(16.0)
                    .pr(16.0)
                    .child(plain_text((index + 1).to_string(), CODE, k.text_subtle).unselectable()),
            )
            .child(el().pr(16.0).child(plain_text(line.clone(), CODE, k.text_default).nowrap().selectable(true)))
    }))
}

fn highlighted(code: &str, lang: CodeLang, k: &Theme) -> El {
    let runs = highlight_colors(code, lang, k);
    // The highlighter's web file may still load. The code is plain until then, in the same place.
    let ink = if runs.is_some() { k.code_text } else { k.text_subtle };
    let spans =
        runs.iter().flat_map(|runs| runs.iter()).map(|(range, ink)| Span::new(range.start, range.end).color(*ink));
    let words = plain_text(code.to_owned(), CODE, ink).nowrap().selectable(true).spans(spans.collect::<Vec<_>>());
    let line_count = code.split('\n').count();
    if line_count == 1 {
        return el().w_full().pl(4.0).child(el().w_full().scroll_x().child(el().pr(16.0).child(words)));
    }
    let numbers =
        col().pl(12.0).pr(16.0).items_end().children(
            (1..=line_count).map(|number| plain_text(number.to_string(), CODE, k.text_subtle).unselectable()),
        );
    el().w_full().pl(4.0).child(
        row()
            .w_full()
            .items_start()
            .child(numbers)
            .child(el().min_w(0.0).grow(1.0).shrink().scroll_x().child(el().pr(16.0).child(words))),
    )
}
