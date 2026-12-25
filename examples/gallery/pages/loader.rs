use kumo_rune::{Loader, Theme};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    vec![
        ("Default Size", Loader::new().build(k)),
        ("Default Size", Loader::new().build(k)),
        ("Custom Size", Loader::new().size_points(24.0).build(k)),
    ]
}
