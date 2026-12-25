use kumo_rune::{Field, Switch, Theme};
use rune::{El, el};

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    let switch = Switch::new("Switch", false).build(k);
    let field = Field::new("Email notifications", switch)
        .horizontal(true)
        .control_first(true)
        .description("Get an email when someone joins your team.")
        .build(k);
    vec![("Switch", el().w(449.797).child(field))]
}
