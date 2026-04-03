// ── Rust concept: modules and visibility ────────────────────────────────────
//
// `pub mod foo` declares a public sub-module, roughly like a sub-package in
// Go.  The files `aux.rs` and `channel.rs` become the `mixer::aux` and
// `mixer::channel` modules.
//
// `pub use foo::Bar` re-exports `Bar` into *this* module's namespace so
// callers can write `mixer::Channel` instead of `mixer::channel::Channel`.
// Go achieves the same effect automatically because all exported identifiers
// in a package are visible at the package level.

pub mod aux;
pub mod channel;

pub use aux::AuxSend;
pub use channel::Channel;

use crate::client::MotuClient;

/// Entry point for the high-level mixer API.
///
/// Obtain one via [`MotuClient::mixer()`].  Methods on `MixerHandle` return
/// lightweight handle types (`Channel`, `AuxSend`) that each borrow a clone
/// of the underlying `MotuClient`.
///
/// **Go analogy:**
/// ```go
/// type MixerHandle struct { client *Client }
/// func (m *MixerHandle) Channel(n int) *Channel { ... }
/// ```
pub struct MixerHandle {
    // `pub(crate)` = visible within this crate but not to external users.
    // The closest Go equivalent is an unexported field (lowercase).
    pub(crate) client: MotuClient,
}

impl MixerHandle {
    pub fn new(client: MotuClient) -> Self {
        Self { client }
    }

    /// Access a main input channel by zero-based index.
    ///
    /// `self.client.clone()` is cheap — it only increments the `Arc` counter
    /// on the shared `reqwest::Client`.  No HTTP connection is duplicated.
    pub fn channel(&self, index: usize) -> Channel {
        Channel::new(self.client.clone(), index)
    }

    /// Access an aux send for a given aux bus and source channel (both zero-based).
    pub fn aux_send(&self, aux_index: usize, channel_index: usize) -> AuxSend {
        AuxSend::new(self.client.clone(), aux_index, channel_index)
    }
}
