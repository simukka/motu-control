use crate::client::MotuClient;
use crate::datastore::{get_f64, set_f64};
use crate::error::Result;
// Import the dB ↔ ratio helpers from the sibling `channel` module.
// In Go this would be a function in the same package — here it lives in a
// sibling module and must be explicitly imported with `use`.
use crate::mixer::channel::{db_to_ratio, ratio_to_db};

/// High-level access to the aux send level for a single source channel on a
/// single aux bus.
///
/// Both `aux_index` and `channel_index` are zero-based.
///
/// **Go analogy:**
/// ```go
/// type AuxSend struct {
///     client       *Client
///     auxIndex     int
///     channelIndex int
/// }
/// ```
pub struct AuxSend {
    client: MotuClient,
    aux_index: usize,
    channel_index: usize,
}

impl AuxSend {
    pub(crate) fn new(client: MotuClient, aux_index: usize, channel_index: usize) -> Self {
        Self {
            client,
            aux_index,
            channel_index,
        }
    }

    // Private path helper — maps aux/channel indices to the device's datastore
    // path, e.g. `"mix/aux/1/ch/0/send"`.
    fn path(&self) -> String {
        format!("mix/aux/{}/ch/{}/send", self.aux_index, self.channel_index)
    }

    /// Read the aux send level in dB.
    ///
    /// Fetches the amplitude ratio from the device and converts to dB.
    pub async fn send_db(&self) -> Result<f64> {
        let ratio = get_f64(&self.client, &self.path()).await?;
        Ok(ratio_to_db(ratio))
    }

    /// Set the aux send level in dB.
    ///
    /// Converts to the device's amplitude ratio before writing.
    pub async fn set_send_db(&self, db: f64) -> Result<()> {
        set_f64(&self.client, &self.path(), db_to_ratio(db)).await
    }

    /// Read the raw send value (amplitude ratio, 0.0–4.0).
    pub async fn send(&self) -> Result<f64> {
        get_f64(&self.client, &self.path()).await
    }

    /// Set the raw send value (amplitude ratio, 0.0–4.0).
    pub async fn set_send(&self, ratio: f64) -> Result<()> {
        set_f64(&self.client, &self.path(), ratio.clamp(0.0, 4.0)).await
    }
}
