//! # motu-control
//!
//! An async Rust library for controlling MOTU 828ES (and compatible AVB)
//! audio interfaces via the [MOTU AVB HTTP/JSON API].
//!
//! ## For Go developers: how this crate is structured
//!
//! If you are coming from Go, the module structure will feel familiar in some
//! ways and different in others:
//!
//! - **`pub mod foo`** declares a sub-module, roughly like a sub-package.
//! - **`pub use foo::Bar`** re-exports a type into this module's namespace —
//!   similar to aliasing a symbol at the package level so callers don't have
//!   to write the full path.
//! - **`//!` comments** (with `!`) are crate/module-level doc comments,
//!   equivalent to Go's package doc comment above the `package` declaration.
//! - **`///` comments** document individual items, like GoDoc comments.
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use motu_control::MotuClient;
//!
//! #[tokio::main]
//! async fn main() -> motu_control::Result<()> {
//!     let client = MotuClient::new("192.168.1.10");
//!
//!     // High-level: set channel 0 fader to -6 dB
//!     let mixer = client.mixer();
//!     mixer.channel(0).set_fader_db(-6.0).await?;
//!
//!     // Raw datastore access
//!     let val = client.get("mix/chan/0/fader").await?;
//!     println!("fader ratio: {val}");
//!
//!     Ok(())
//! }
//! ```
//!
//! [MOTU AVB HTTP/JSON API]: https://cdn-data.motu.com/downloads/audio/AVB/docs/MOTU%20AVB%20Web%20API.pdf

pub mod client;
pub mod datastore;
pub mod eq;
pub mod error;
pub mod mixer;
pub mod routing;

pub use client::MotuClient;
pub use eq::{EqBand, EqBandType};
pub use error::{MotuError, Result};
pub use mixer::MixerHandle;
pub use routing::RoutingGrid;

