//! The Shop page between the saved state and the interface.
use crate::config::Config;
use pal_core::{ShopAct, ShopView};

pub fn view(_config: &Config) -> ShopView {
    ShopView::default()
}

pub fn act(_config: &mut Config, act: ShopAct) {
    match act {}
}
