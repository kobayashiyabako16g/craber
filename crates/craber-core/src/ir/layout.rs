//! Where a table sits.
//!
//! Part of the wire format like everything else in [`ir`](crate::ir), but a
//! different fact about a schema: [`schema`](super::schema) is what the database
//! said, and this is what CrabER decided about drawing it.
//!
//! There is one position per table because there is one way a node is drawn:
//! every column, always. The format used to carry three — one per "detail
//! level", a shorter node packing differently — but the viewer only ever read
//! the tallest, and the other two cost the layout an array per level at every
//! step for coordinates nobody drew.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Top-left corner of a table node on the canvas, assigned by `craber-layout`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Position {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
