//! Plain code view and language mapping.

use std::ops::Range;
use std::rc::Rc;

use rune::{El, Span, TextStyle, col, el, row};

use super::markdown::say_aligned;
use super::types::RenderCodeInput;
use crate::Theme;
use crate::Token;

/// The viewer highlights at most this many lines. Longer files use the plain table.
pub const MAX_LINES: usize = 5000;

/// Colours tokens in `code` for `language`. The app supplies one; without it code is plain.
pub type Highlighter = Rc<dyn Fn(&str, &str) -> Vec<(Range<usize>, Token)>>;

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

/// The file view's code renderer. Supply a highlighter to colour supported languages.
#[derive(Clone, Default)]
pub struct CodeView {
    highlighter: Option<Highlighter>,
}

impl CodeView {
    pub fn new() -> CodeView {
        CodeView::default()
    }

    /// Uses `highlighter` to colour tokens. Without one, all files show as plain code.
    pub fn highlighter(mut self, highlighter: impl Fn(&str, &str) -> Vec<(Range<usize>, Token)> + 'static) -> Self {
        self.highlighter = Some(Rc::new(highlighter));
        self
    }

    /// Colours code with a highlighter the app already shares.
    pub fn shared_highlighter(mut self, highlighter: Highlighter) -> Self {
        self.highlighter = Some(highlighter);
        self
    }

    pub fn build(&self, input: &RenderCodeInput, k: &Theme) -> El {
        artifacts_code(input, self.highlighter.as_ref(), k)
    }
}

/// Draws `input` with the language's tokens when a highlighter is present.
pub fn artifacts_code(input: &RenderCodeInput, highlighter: Option<&Highlighter>, k: &Theme) -> El {
    let Some(language) = code_language(&input.path) else {
        return ArtifactsPlainCode::new(input.lines.clone()).build(k);
    };
    let Some(highlight) = highlighter else {
        return ArtifactsPlainCode::new(input.lines.clone()).build(k);
    };
    if input.lines.len() > MAX_LINES {
        return ArtifactsPlainCode::new(input.lines.clone()).build(k);
    }
    let code = strip_trailing_newline(&input.contents);
    let tokens = highlight(code, language);
    highlighted(code, &tokens, k)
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
                    .child(say_aligned((index + 1).to_string(), CODE, k.text_subtle).unselectable()),
            )
            .child(el().pr(16.0).child(say_aligned(line.clone(), CODE, k.text_default).nowrap().selectable(true)))
    }))
}

fn highlighted(code: &str, tokens: &[(Range<usize>, Token)], k: &Theme) -> El {
    let spans: Vec<Span> = tokens
        .iter()
        .filter(|(range, _)| range.start < range.end && range.end <= code.len())
        .map(|(range, token)| {
            let color = match token {
                Token::Keyword => k.code_keyword,
                Token::Function => k.code_function,
                Token::Parameter => k.code_parameter,
                Token::Constant => k.code_constant,
            };
            Span::new(range.start, range.end).color(color)
        })
        .collect();
    let words = say_aligned(code.to_owned(), CODE, k.code_text).nowrap().selectable(true).spans(spans);
    let line_count = code.split('\n').count();
    if line_count == 1 {
        return el().w_full().pl(4.0).child(el().w_full().scroll_x().child(el().pr(16.0).child(words)));
    }
    let numbers =
        col().pl(12.0).pr(16.0).items_end().children(
            (1..=line_count).map(|number| say_aligned(number.to_string(), CODE, k.text_subtle).unselectable()),
        );
    el().w_full().pl(4.0).child(
        row()
            .w_full()
            .items_start()
            .child(numbers)
            .child(el().min_w(0.0).grow(1.0).shrink().scroll_x().child(el().pr(16.0).child(words))),
    )
}
