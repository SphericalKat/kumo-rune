use kumo_rune::type_::SM;
use kumo_rune::{Field, Input, Switch, Theme};
use rune::{El, Span, TextEdit, col, el, rich};

use super::Demos;

#[derive(Default)]
pub struct State {
    email: TextEdit,
}

fn state(s: &mut crate::State) -> &mut State {
    &mut s.pages.field
}


/// An error message with one word in bold, as the Kumo page writes it.
fn message(before: &str, strong: &str, after: &str, k: &Theme) -> El {
    let full = format!("{before}{strong}{after}");
    let start = before.len();
    rich(full, vec![Span::new(start, start + strong.len()).weight(700.0)])
        .font(SM.lh(13.0 * 1.375))
        .color(k.text_danger)
        .wrap()
}

pub fn demos(s: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let switch = Switch::new("Switch", false).build(k);
    let field = Field::new("Email notifications", switch)
        .horizontal(true)
        .control_first(true)
        .description("Get an email when someone joins your team.")
        .build(k);
    let email = Input::new(&s.pages.field.email)
        .placeholder("you@example.com")
        .on_edit(|s: &mut crate::State| &mut state(s).email)
        .build(k);
    let error = Field::new("Email", email)
        .error(message("Please enter a valid ", "email", " address.", k))
        .build(k);
    vec![("Switch", el().w(449.797).child(field)), ("Error Content", col().w(320.0).child(error))]
}
