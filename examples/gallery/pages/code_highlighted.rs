use kumo_rune::{Code, CodeLang, CodeVariant, Theme};
use rune::{El, col, el};

use super::Demos;

#[derive(Default)]
pub struct State {}

const BASIC: &str = r##"const greeting = "Hello, World!";
console.log(greeting);"##;
const TYPESCRIPT: &str = r##"interface User {
  id: string;
  name: string;
  email: string;
}

async function fetchUser(id: string): Promise<User> {
  const response = await fetch(`/api/users/${id}`);
  return response.json();
}"##;
const REACT: &str = r##"import { useState } from "react";

export function Counter() {
  const [count, setCount] = useState(0);
  
  return (
    <button onClick={() => setCount(c => c + 1)}>
      Count: {count}
    </button>
  );
}"##;
const BASH: &str = r##"# Install Kumo
npm install @cloudflare/kumo

# Or with pnpm
pnpm add @cloudflare/kumo

# Start development server
pnpm dev"##;
const JSON: &str = r##"{
  "name": "@cloudflare/kumo",
  "version": "1.9.0",
  "dependencies": {
    "react": "^19.0.0",
    "shiki": "^4.0.0"
  }
}"##;
const CSS: &str = r##".button {
  background: var(--color-brand);
  border-radius: 0.5rem;
  padding: 0.5rem 1rem;
  
  &:hover {
    background: var(--color-brand-hover);
  }
}"##;
const HIGHLIGHT: &str = r##"function processData(items: string[]) {
  // Filter out empty items
  const filtered = items.filter(Boolean);
  
  // Transform to uppercase (highlighted)
  const transformed = filtered.map(item => item.toUpperCase());
  
  // Return sorted result
  return transformed.toSorted();
}"##;
const LINES: &str = r##"import { useState, useEffect } from "react";

export function useWindowSize() {
  const [size, setSize] = useState({ width: 0, height: 0 });
  
  useEffect(() => {
    function handleResize() {
      setSize({
        width: window.innerWidth,
        height: window.innerHeight,
      });
    }
    
    handleResize();
    window.addEventListener("resize", handleResize);
    return () => window.removeEventListener("resize", handleResize);
  }, []);
  
  return size;
}"##;
const COPY: &str = r##"npm install @cloudflare/kumo"##;
const PLAIN: &str = r##"type EmbeddedOptions = {
  enabled: boolean;
  target: string;
};

const options = {
  enabled: true,
  target: "#preview",
} satisfies EmbeddedOptions;

console.log(options);"##;
const FULL: &str = r##"import { ShikiProvider, CodeHighlighted } from "@cloudflare/kumo/code";

export function CodeExample({ code, language }: Props) {
  return (
    <ShikiProvider
      engine="javascript"
      languages={["tsx", "typescript", "bash", "json"]}
    >
      <CodeHighlighted
        code={code}
        lang={language}
        showCopyButton
      />
    </ShikiProvider>
  );
}"##;
const SHARED_TS: &str = r##"const config = { theme: "dark" };"##;
const SHARED_BASH: &str = r##"npm run build"##;
const SHARED_JSON: &str = r##"{ "success": true }"##;

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let plain_left = {
        let block = Code::new(PLAIN).lang(CodeLang::TypeScript).variant(CodeVariant::Plain).show_line_numbers(true);
        el().padding(8.0).border_sides([0.0, 1.0, 0.0, 0.0], k.line).border_layout().child(block.build(k))
    };
    let plain_right = {
        let block = Code::new(PLAIN)
            .lang(CodeLang::TypeScript)
            .variant(CodeVariant::Plain)
            .show_copy_button(true)
            .highlight_lines([6, 7, 8, 9])
            .copies(&s.ui, "code-plain-copy");
        el().padding(8.0).child(block.build(k))
    };
    let plain = col()
        .w_fit()
        .radius(4.0)
        .border(1.0, k.line)
        .border_layout()
        .child(plain_left)
        .child(plain_right);
    vec![
        ("Basic", Code::new(BASIC).lang(CodeLang::TypeScript).build(k)),
        ("TypeScript", Code::new(TYPESCRIPT).lang(CodeLang::TypeScript).build(k)),
        ("React", Code::new(REACT).lang(CodeLang::Tsx).build(k)),
        ("Bash", Code::new(BASH).lang(CodeLang::Bash).build(k)),
        ("JSON", Code::new(JSON).lang(CodeLang::Json).build(k)),
        ("CSS", Code::new(CSS).lang(CodeLang::Css).build(k)),
        (
            "Highlight Lines",
            Code::new(HIGHLIGHT).lang(CodeLang::TypeScript).highlight_lines([5, 6]).build(k),
        ),
        (
            "Line Numbers",
            Code::new(LINES).lang(CodeLang::TypeScript).show_line_numbers(true).build(k),
        ),
        (
            "Copy Button",
            Code::new(COPY).lang(CodeLang::Bash).show_copy_button(true).copies(&s.ui, "code-copy").build(k),
        ),
        ("Plain", plain),
        (
            "Full Featured",
            Code::new(FULL)
                .lang(CodeLang::Tsx)
                .show_copy_button(true)
                .highlight_lines([6, 7, 8, 9])
                .copies(&s.ui, "code-full")
                .build(k),
        ),
        (
            "Shared Provider",
            col()
                .gap(16.0)
                .child(Code::new(SHARED_TS).lang(CodeLang::TypeScript).build(k))
                .child(Code::new(SHARED_BASH).lang(CodeLang::Bash).build(k))
                .child(Code::new(SHARED_JSON).lang(CodeLang::Json).build(k)),
        ),
    ]
}
