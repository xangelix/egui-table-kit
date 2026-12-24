pub mod delegate;
pub mod error;
pub mod filter;
pub mod header;
pub mod highlights;
pub mod interaction;
pub mod layout;
pub mod operations;
pub mod state;
pub mod table;

/// The `roaring` crate behind [`TableState`](state::TableState)'s row sets and
/// [`Highlights`](highlights::Highlights), re-exported so you build those bitmaps with the exact
/// version this crate uses.
pub use roaring;

#[cfg(test)]
mod interaction_tests;
#[cfg(test)]
mod lazy_tests;
#[cfg(test)]
mod locale_tests;

include!(concat!(env!("OUT_DIR"), "/static_cache.rs"));
