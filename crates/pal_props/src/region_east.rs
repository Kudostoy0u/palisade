//! Props that only region `east` uses (Meridian, Cape Light and the lagoon). Registered as `east/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
#[allow(unused_imports)]
use crate::clutter::{p, px, util::*, Prop};
#[allow(unused_imports)]
use pal_core::*;

pub const PROPS: &[Prop] = &[];
