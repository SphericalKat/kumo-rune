use kumo_rune::type_::SM;
use kumo_rune::{Field, Input, Switch, Theme};
use rune::{El, Span, TextEdit, col, el, rich};

use super::Demos;

#[derive(Default)]
pub struct State {
    // code: Error Content
    email: TextEdit,
    // end
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Switch
    let switch = Switch::new("Switch", false).build(k);
    let field = Field::new("Email notifications", switch)
        .horizontal(true)
        .control_first(true)
        .description("Get an email when someone joins your team.")
        .build(k);
    let switch_row = el().w(449.797).child(field);
    // end

    // code: Error Content
    let email = Input::new(&s.pages.field.email)
        .placeholder("you@example.com")
        .on_edit(|s: &mut crate::State| &mut s.pages.field.email)
        .build(k);
    let error = Field::new("Email", email).error(message("Please enter a valid ", "email", " address.", k)).build(k);
    let error_col = col().w(320.0).child(error);
    // end

    vec![("Switch", switch_row), ("Error Content", error_col)]
}

// code: Error Content
/// An error message with one word in bold.
fn message(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let full = format!("{before}{strong}{after}");
    let start = before.len();
    rich(full, vec![Span::new(start, start + strong.len()).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap()
}
// end
