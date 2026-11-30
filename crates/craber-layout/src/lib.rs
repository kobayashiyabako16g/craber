//! Diagram layout: turning a [`Schema`] into coordinates.
//!
//! Layout runs in Rust rather than in the browser on purpose: positions are
//! part of `schema.json`, so every consumer of it — the static site, `serve`,
//! the WASM demo — draws the same diagram, and the frontend never re-lays-out
//! on load.

//!
//! There is one layout and so no trait over it: an abstraction with a single
//! implementor only added an import to every caller. A second algorithm is the
//! time to find out what the two have in common.

mod sugiyama;

pub use sugiyama::SugiyamaLayout;
