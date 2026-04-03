use serde_json::Value;

use crate::client::MotuClient;
use crate::error::Result;

/// High-level access to the MOTU routing grid.
///
/// The routing grid controls which physical or virtual inputs are assigned to
/// each output bus.  Each output bus has numbered source slots; writing a
/// source index into a slot connects that input to the output.
///
/// Obtain a `RoutingGrid` via [`MotuClient::routing()`].
///
/// **Go analogy:**
/// ```go
/// type RoutingGrid struct { client *Client }
/// func (r *RoutingGrid) SetOutputSource(out, slot int, source uint32) error
/// ```
pub struct RoutingGrid {
    // The `MotuClient` is `Clone`, so this struct owns its own handle (which
    // shares the underlying connection pool via `Arc`).  In Go you would
    // embed a `*Client` pointer instead.
    client: MotuClient,
}

impl RoutingGrid {
    pub fn new(client: MotuClient) -> Self {
        Self { client }
    }

    /// Read the full routing subtree from the datastore.
    ///
    /// Returns a raw [`serde_json::Value`] (like Go's `json.RawMessage`) that
    /// you can inspect to see all current routing assignments.
    pub async fn get_all(&self) -> Result<Value> {
        self.client.get("mix/main").await
    }

    /// Read the source assigned to output bus `out_index`, slot `slot`.
    ///
    /// Returns the raw source value as reported by the device — typically an
    /// integer index into the device's input list.
    pub async fn get_output_source(&self, out_index: usize, slot: usize) -> Result<Value> {
        let path = format!("mix/main/{out_index}/src/{slot}");
        self.client.get(&path).await
    }

    /// Assign input `source` to output bus `out_index`, slot `slot`.
    ///
    /// `source` is the integer index of the desired input as defined by the
    /// MOTU AVB routing table for your specific device configuration.
    ///
    /// `u32` is Go's `uint32` — an unsigned 32-bit integer.
    pub async fn set_output_source(
        &self,
        out_index: usize,
        slot: usize,
        source: u32,
    ) -> Result<()> {
        let path = format!("mix/main/{out_index}/src/{slot}");
        self.client
            .patch(&path, serde_json::json!({ "value": source }))
            .await
    }
}
