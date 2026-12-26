use kumo_rune::{Code, CodeLang, CodeVariant, Theme};
use rune::{El, col, el};

use super::Demos;
use crate::source;

#[derive(Default)]
pub struct State {}

const BASIC: &str = r##"let greeting = "Hello, World!";
println!("{greeting}");"##;
const RESULT: &str = r##"struct User {
    id: String,
    name: String,
    email: String,
}

fn fetch_user(id: &str) -> Result<User, Error> {
    let response = client.get(format!("/api/users/{id}")).send()?;
    response.json()
}"##;
const RUST: &str = r##"use kumo_rune::{Button, Text, Theme};
use rune::{Cx, El, col};

struct State {
    count: u32,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Theme::of(cx.system_dark());
    col()
        .child(Text::new(format!("Count: {}", s.count)).build(k))
        .child(Button::new("Add one").on_press(|s: &mut State| s.count += 1).build(k))
}"##;
const BASH: &str = r##"# Add kumo-rune to your app
cargo add kumo-rune --git https://github.com/SphericalKat/kumo-rune --branch main

# Run the app
cargo run"##;
const TOML: &str = r##"[package]
name = "my-app"
version = "0.1.0"
edition = "2024"

[dependencies]
kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", branch = "main" }
rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }"##;
const DIFF: &str = r##"--- a/Cargo.toml
+++ b/Cargo.toml
@@ -6,2 +6,3 @@
 [dependencies]
+kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", branch = "main" }
 rune = { git = "https://github.com/anomalyco/rune", rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75" }"##;
const HIGHLIGHT: &str = r##"fn process_names(names: &[String]) -> Vec<String> {
    // Skip empty names
    let kept: Vec<&String> = names.iter().filter(|n| !n.is_empty()).collect();
    
    // Upper-case each name (highlighted)
    let mut result: Vec<String> = kept.iter().map(|n| n.to_uppercase()).collect();
    
    // Sort and return
    result.sort();
    result
}"##;
const LINES: &str = r##"use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    counts
}"##;
const COPY: &str = r##"cargo add kumo-rune --git https://github.com/SphericalKat/kumo-rune --branch main"##;
const PLAIN: &str = r##"struct EmbeddedOptions {
    enabled: bool,
    target: String,
}

let options = EmbeddedOptions {
    enabled: true,
    target: "#preview".to_string(),
};

println!("{}", options.target);"##;
const FULL: &str = r##"use kumo_rune::{Code, Theme};
use rune::{El, col};

fn code_example(code: &str, k: &'static Theme) -> El {
    col().child(
        Code::new(code)
            .show_copy_button(true)
            .show_line_numbers(true)
            .build(k),
    )
}"##;
const SHARED_RUST: &str = r##"let k = Theme::of(cx.system_dark());"##;
const SHARED_BASH: &str = r##"cargo run"##;
const SHARED_TOML: &str = r##"kumo-rune = { git = "https://github.com/SphericalKat/kumo-rune", branch = "main" }"##;

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Basic | Result | Rust | Highlight Lines | Line Numbers | Plain | Full Featured | Shared Provider
    // `source::rust(code)` is `Code::new(code)` with the words coloured by `.token(range, token)`.
    // end

    // code: Basic
    let basic = source::rust(BASIC).build(k);
    // end

    // code: Result
    let result = source::rust(RESULT).build(k);
    // end

    // code: Rust
    let rust_block = source::rust(RUST).build(k);
    // end

    // code: Bash
    let bash = Code::new(BASH).lang(CodeLang::Bash).build(k);
    // end

    // code: TOML
    let toml = Code::new(TOML).lang(CodeLang::Toml).build(k);
    // end

    // code: Diff
    let diff = Code::new(DIFF).lang(CodeLang::Diff).build(k);
    // end

    // code: Highlight Lines
    let highlight_lines = source::rust(HIGHLIGHT).highlight_lines([5, 6]).build(k);
    // end

    // code: Line Numbers
    let line_numbers = source::rust(LINES).show_line_numbers(true).build(k);
    // end

    // code: Copy Button
    let copy_button = Code::new(COPY).lang(CodeLang::Bash).show_copy_button(true).copies(&s.ui, "code-copy").build(k);
    // end

    // code: Plain
    let plain_left = {
        let block = source::rust(PLAIN).variant(CodeVariant::Plain).show_line_numbers(true);
        el().padding(8.0).border_sides([0.0, 1.0, 0.0, 0.0], k.line).border_layout().child(block.build(k))
    };
    let plain_right = {
        let block = source::rust(PLAIN)
            .variant(CodeVariant::Plain)
            .show_copy_button(true)
            .highlight_lines([6, 7, 8, 9])
            .copies(&s.ui, "code-plain-copy");
        el().padding(8.0).child(block.build(k))
    };
    let plain = col().w_fit().radius(4.0).border(1.0, k.line).border_layout().child(plain_left).child(plain_right);
    // end

    // code: Full Featured
    let full_featured =
        source::rust(FULL).show_copy_button(true).highlight_lines([6, 7, 8, 9]).copies(&s.ui, "code-full").build(k);
    // end

    // code: Shared Provider
    let shared_provider = col()
        .child(source::rust(SHARED_RUST).build(k))
        .child(Code::new(SHARED_BASH).lang(CodeLang::Bash).build(k))
        .child(Code::new(SHARED_TOML).lang(CodeLang::Toml).build(k));
    // end

    vec![
        ("Basic", basic),
        ("Result", result),
        ("Rust", rust_block),
        ("Bash", bash),
        ("TOML", toml),
        ("Diff", diff),
        ("Highlight Lines", highlight_lines),
        ("Line Numbers", line_numbers),
        ("Copy Button", copy_button),
        ("Plain", plain),
        ("Full Featured", full_featured),
        ("Shared Provider", shared_provider),
    ]
}
