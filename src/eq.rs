use crate::client::MotuClient;
use crate::datastore::{get_bool, get_f64, set_bool, set_f64};
use crate::error::Result;

// ── Rust concept: `enum` ─────────────────────────────────────────────────────
//
// Rust enums are much richer than Go's `iota` constants.  Each variant can
// carry different data (though not needed here), and the compiler guarantees
// exhaustive handling in `match` expressions — if you add a new variant and
// forget to handle it somewhere, the build fails.
//
// `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` generates several traits:
//
//   • `Debug`      — `{:?}` formatting, like implementing `String()`
//   • `Clone`      — explicit `.clone()` method
//   • `Copy`       — marks the type as "trivially copyable by value" so the
//                    compiler copies it automatically (like small integers in
//                    Go).  Types that are `Copy` do not need `.clone()`.
//   • `PartialEq`  — the `==` operator, like implementing `Equal(other T) bool`
//   • `Eq`         — signals that `==` is a total (reflexive, symmetric,
//                    transitive) equivalence relation

/// The shape of a parametric EQ filter.
///
/// **Go analogy:** a set of typed constants:
/// ```go
/// type EqBandType int
/// const (
///     LowShelf  EqBandType = iota
///     Peak
///     HighShelf
///     LowPass
///     HighPass
/// )
/// ```
///
/// The key difference: in Go you could accidentally pass any `int` where an
/// `EqBandType` is expected.  In Rust, the type system prevents that entirely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqBandType {
    LowShelf,
    Peak,
    HighShelf,
    LowPass,
    HighPass,
}

impl EqBandType {
    // `match` is Rust's `switch` — but it is *exhaustive*: every variant must
    // be handled or the code does not compile.  There is no accidental
    // fall-through, and there is no need for a `default` case if all variants
    // are listed.
    //
    // `&'static str` is a string slice whose data lives for the entire program
    // lifetime (stored in the binary's read-only data segment).  In Go this
    // is simply `string`.
    fn as_str(self) -> &'static str {
        match self {
            EqBandType::LowShelf  => "lowshelf",
            EqBandType::Peak      => "mid",
            EqBandType::HighShelf => "highshelf",
            EqBandType::LowPass   => "lowpass",
            EqBandType::HighPass  => "highpass",
        }
    }
}

/// High-level access to a single parametric EQ band on a channel.
///
/// The MOTU 828ES exposes EQ bands by named filter type rather than by a
/// numeric band index.  Use [`EqBandType`] to select the filter shape.
///
/// Obtain an `EqBand` by constructing it directly:
/// ```rust,no_run
/// # use motu_control::{MotuClient, EqBand, EqBandType};
/// # let client = MotuClient::new("192.168.1.10");
/// let eq = EqBand::new(client, 0, EqBandType::HighShelf);
/// ```
///
/// **Go analogy:**
/// ```go
/// type EqBand struct {
///     client       *Client
///     channelIndex int
///     bandType     EqBandType
/// }
/// ```
pub struct EqBand {
    client: MotuClient,
    channel_index: usize,
    // Storing the enum variant directly — in Go you would store an `EqBandType`
    // int and use it to build the string path.  Same idea here, but the Rust
    // compiler ensures only valid variants can be stored.
    band_type: EqBandType,
}

impl EqBand {
    pub fn new(client: MotuClient, channel_index: usize, band_type: EqBandType) -> Self {
        Self {
            client,
            channel_index,
            band_type,
        }
    }

    // Builds the full datastore path for a leaf parameter on this EQ band,
    // e.g. `"mix/chan/0/eq/highshelf/freq"`.
    fn path(&self, leaf: &str) -> String {
        format!(
            "mix/chan/{}/eq/{}/{}",
            self.channel_index,
            self.band_type.as_str(),
            leaf
        )
    }

    /// Read whether this EQ band is enabled.
    pub async fn enabled(&self) -> Result<bool> {
        get_bool(&self.client, &self.path("enable")).await
    }

    /// Enable or disable this EQ band.
    pub async fn set_enabled(&self, enabled: bool) -> Result<()> {
        set_bool(&self.client, &self.path("enable"), enabled).await
    }

    /// Read the centre / corner frequency in Hz.
    pub async fn freq(&self) -> Result<f64> {
        get_f64(&self.client, &self.path("freq")).await
    }

    /// Set the centre / corner frequency in Hz.
    pub async fn set_freq(&self, hz: f64) -> Result<()> {
        set_f64(&self.client, &self.path("freq"), hz).await
    }

    /// Read the gain in dB (shelving and peaking bands only).
    pub async fn gain_db(&self) -> Result<f64> {
        get_f64(&self.client, &self.path("gain")).await
    }

    /// Set the gain in dB (shelving and peaking bands only).
    pub async fn set_gain_db(&self, db: f64) -> Result<()> {
        set_f64(&self.client, &self.path("gain"), db).await
    }

    /// Read the bandwidth / Q factor.
    pub async fn bandwidth(&self) -> Result<f64> {
        get_f64(&self.client, &self.path("bw")).await
    }

    /// Set the bandwidth / Q factor.
    pub async fn set_bandwidth(&self, bw: f64) -> Result<()> {
        set_f64(&self.client, &self.path("bw"), bw).await
    }
}
