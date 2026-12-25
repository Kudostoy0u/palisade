//! Placeholders from the first version of the Item Shop, kept because other crates may name them: the page itself
//! speaks [`crate::StoreView`] and [`crate::StoreAct`], see `stores.rs`.

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ShopView {}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ShopAct {}
