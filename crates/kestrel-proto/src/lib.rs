//! Frozen protocol contract for Kestrel.
//!
//! All 7 workspace crates depend on these types and traits so humans and parallel
//! agents can implement server, crypto, media, transport, and GPUI layers without
//! merge conflicts.

pub mod error;
pub mod ids;
pub mod messages;
pub mod storage;
pub mod traits;
pub mod wire;

pub use error::{ProtoError, Result};
pub use ids::*;
pub use messages::*;
pub use wire::*;
