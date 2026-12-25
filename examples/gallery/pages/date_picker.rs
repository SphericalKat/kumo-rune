use kumo_rune::Theme;
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, _: f32, _: f32, _: &'static Theme, _: &mut Vec<El>) -> Demos {
    vec![]
}
