use crate::client::MotuClient;
use crate::datastore::{get_bool, get_f64, set_bool, set_f64};
use crate::error::Result;

// ── Fader value encoding ─────────────────────────────────────────────────────
//
// The MOTU device does not use dB values directly on the wire.  Instead it
// uses a linear amplitude ratio in `[0.0, 4.0]`:
//
//   ratio 0.0  =  silence (−∞ dB)
//   ratio 1.0  =  unity gain (0 dB)
//   ratio 4.0  =  +12 dB (maximum)
//
// The helpers below convert between dB and ratio so callers can always work
// in the more familiar dB domain.

/// Convert a dB value to a linear amplitude ratio used by the MOTU API.
///
/// The result is clamped to `[0.0, 4.0]` (the device's valid range).
///
/// **Math:** `ratio = 10^(dB / 20)`, which is the standard dB-to-linear
/// conversion for amplitude (not power).
///
/// **Go analogy:** `func dBToRatio(db float64) float64`
pub fn db_to_ratio(db: f64) -> f64 {
    // `f64` in Rust is Go's `float64`.
    // `.clamp(lo, hi)` is equivalent to `math.Max(lo, math.Min(hi, x))` in Go.
    10f64.powf(db / 20.0).clamp(0.0, 4.0)
}

/// Convert a linear amplitude ratio returned by the MOTU API to dB.
///
/// Returns `f64::NEG_INFINITY` (equivalent to Go's `math.Inf(-1)`) for a
/// ratio of zero or less, representing silence.
pub fn ratio_to_db(ratio: f64) -> f64 {
    if ratio <= 0.0 {
        f64::NEG_INFINITY // like math.Inf(-1) in Go
    } else {
        20.0 * ratio.log10()
    }
}

/// High-level access to a single mixer input channel.
///
/// Obtain one via [`MixerHandle::channel()`].  All state lives on the device;
/// this struct is just a thin handle that knows the channel index and holds a
/// reference to the HTTP client.
///
/// Channel indices are zero-based.  On the 828ES, channels 0–7 are the
/// analogue inputs; higher indices address digital sources.
///
/// **Go analogy:**
/// ```go
/// type Channel struct {
///     client *Client
///     index  int
/// }
/// ```
pub struct Channel {
    client: MotuClient,
    index: usize, // `usize` is the native pointer-size unsigned integer, like `uint` in Go
}

impl Channel {
    // `pub(crate)` limits visibility to this crate — equivalent to an
    // unexported constructor function in Go.
    pub(crate) fn new(client: MotuClient, index: usize) -> Self {
        // Struct literal syntax — same concept as Go's `Channel{client: c, index: i}`.
        Self { client, index }
    }

    // Private helper that builds the datastore path for a leaf under this
    // channel, e.g. `"mix/chan/3/fader"`.  Not `pub` — unexported in Go terms.
    fn path(&self, leaf: &str) -> String {
        format!("mix/chan/{}/{}", self.index, leaf)
    }

    // ── Note on `&self` vs `&mut self` ───────────────────────────────────────
    //
    // Every method here takes `&self` (shared, immutable borrow) even the
    // "set" methods.  That is intentional: the Rust *struct* never changes —
    // only the *device* changes state over HTTP.  This is different from Go
    // pointer receivers that modify the struct in memory.

    /// Read the fader level in dB.
    ///
    /// Fetches the raw ratio from the device and converts to dB.
    pub async fn fader_db(&self) -> Result<f64> {
        let ratio = get_f64(&self.client, &self.path("fader")).await?;
        Ok(ratio_to_db(ratio))
    }

    /// Set the fader level in dB.
    ///
    /// Converts `db` to the device's amplitude ratio format before sending.
    pub async fn set_fader_db(&self, db: f64) -> Result<()> {
        set_f64(&self.client, &self.path("fader"), db_to_ratio(db)).await
    }

    /// Read the raw fader value (amplitude ratio, 0.0–4.0).
    ///
    /// Use this when you want the device's native format without conversion.
    pub async fn fader(&self) -> Result<f64> {
        get_f64(&self.client, &self.path("fader")).await
    }

    /// Set the raw fader value (amplitude ratio, 0.0–4.0).
    pub async fn set_fader(&self, ratio: f64) -> Result<()> {
        set_f64(&self.client, &self.path("fader"), ratio.clamp(0.0, 4.0)).await
    }

    /// Read whether this channel is muted.
    pub async fn mute(&self) -> Result<bool> {
        get_bool(&self.client, &self.path("mute")).await
    }

    /// Mute or un-mute this channel.
    pub async fn set_mute(&self, mute: bool) -> Result<()> {
        set_bool(&self.client, &self.path("mute"), mute).await
    }

    /// Read the pan position in the range `[-1.0, 1.0]` (left → right).
    pub async fn pan(&self) -> Result<f64> {
        get_f64(&self.client, &self.path("pan")).await
    }

    /// Set the pan position in the range `[-1.0, 1.0]`.
    pub async fn set_pan(&self, pan: f64) -> Result<()> {
        set_f64(&self.client, &self.path("pan"), pan.clamp(-1.0, 1.0)).await
    }

    /// Read whether this channel is soloed.
    pub async fn solo(&self) -> Result<bool> {
        get_bool(&self.client, &self.path("solo")).await
    }

    /// Solo or un-solo this channel.
    pub async fn set_solo(&self, solo: bool) -> Result<()> {
        set_bool(&self.client, &self.path("solo"), solo).await
    }
}
