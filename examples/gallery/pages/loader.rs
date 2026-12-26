use kumo_rune::{Loader, Theme};
use rune::El;

use super::Demos;

#[derive(Default)]
pub struct State {}

pub fn demos(_: &crate::State, k: &'static Theme, _: &mut Vec<El>) -> Demos {
    // code: Default Size
    let default_size = Loader::new().build(k);
    // end

    // The second "Default Size" demo is the same loader as the first.
    let default_size_again = Loader::new().build(k);

    // code: Custom Size
    let custom_size = Loader::new().size_points(24.0).build(k);
    // end

    vec![("Default Size", default_size), ("Default Size", default_size_again), ("Custom Size", custom_size)]
}
