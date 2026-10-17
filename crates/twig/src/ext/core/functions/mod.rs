//! Native functions of the core extension.

mod constant;
mod cycle;
mod max;
mod min;
pub mod range;

use crate::runtime::Natives;

pub(super) fn register(n: &mut Natives) {
    range::register(n);
    max::register(n);
    min::register(n);
    cycle::register(n);
    constant::register(n);
}
