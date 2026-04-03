use serde_json::Value;

use crate::client::MotuClient;
use crate::error::Result;

// ── Rust concept: `Option<T>` ────────────────────────────────────────────────
//
// Rust has no `nil` / `null`.  Instead, values that might be absent are
// wrapped in `Option<T>`:
//
//   `Some(x)` — a value is present         (like a non-nil pointer in Go)
//   `None`    — no value                   (like nil in Go)
//
// This is *type-safe*: the compiler forces you to handle the `None` case
// before you can use the inner value.  In Go you would write:
//
//   if val, ok := map[key]; ok { use(val) }
//
// In Rust the equivalent is:
//
//   if let Some(val) = map.get(key) { use(val) }
//
// Methods like `.and_then`, `.or_else`, `.map`, and `.unwrap_or` let you
// chain Option operations without nested if-statements.

/// Strip surrounding quotes from a raw ETag header value.
///
/// ETags may arrive as `"123"` (with quotes) or `123` (without).
pub fn parse_etag(raw: &str) -> String {
    raw.trim_matches('"').to_owned()
}

/// A thin wrapper around a raw JSON [`Value`] returned from the datastore,
/// paired with the path it was read from.
///
/// **Go analogy:** a simple struct carrying a `json.RawMessage` plus helpers
/// to cast it to concrete types.
///
/// `#[derive(Debug, Clone)]` asks the compiler to generate:
///   - `Debug` — enables `{:?}` formatting (like implementing `String()`)
///   - `Clone` — enables `.clone()` to make an explicit deep copy
///
/// In Go, copying a struct is implicit.  In Rust you must be explicit so the
/// compiler can track ownership.
#[derive(Debug, Clone)]
pub struct DatastoreEntry {
    pub path: String,
    pub value: Value,
}

impl DatastoreEntry {
    pub fn new(path: impl Into<String>, value: Value) -> Self {
        Self {
            path: path.into(),
            value,
        }
    }

    /// Return the inner value as an `f64`, if it is numeric.
    ///
    /// Returns `None` (not `nil`) if the value is not a number — the caller
    /// must handle that case explicitly (the compiler enforces this).
    pub fn as_f64(&self) -> Option<f64> {
        self.value.as_f64()
    }

    /// Return the inner value as a `bool`.
    ///
    /// The MOTU API sometimes uses `0` / `1` integers for booleans, so this
    /// method accepts both JSON booleans and 0/1 numbers.
    ///
    /// `.or_else(|| ...)` chains two `Option` sources — equivalent to:
    /// ```go
    /// if b, ok := v.AsBool(); ok { return b, true }
    /// if n, ok := v.AsFloat(); ok { return n != 0, true }
    /// return false, false
    /// ```
    pub fn as_bool(&self) -> Option<bool> {
        self.value.as_bool().or_else(|| {
            self.value
                .as_f64()
                .map(|n| n != 0.0)
        })
    }

    /// Return the inner value as a `&str`.
    ///
    /// `&str` is a borrowed string slice — like a Go `string` but it carries
    /// an explicit lifetime tied to the `DatastoreEntry` that owns the data.
    /// The compiler ensures you cannot use this `&str` after the entry is
    /// dropped (freed).
    pub fn as_str(&self) -> Option<&str> {
        self.value.as_str()
    }
}

// ── The helper functions below are module-private building blocks used by the
// higher-level mixer, EQ, and routing types.  Not `pub`, so they are invisible
// to callers outside this crate — like unexported functions in a Go package.

/// Read a single leaf value from the datastore and return it as a `f64`.
///
/// The MOTU device sometimes wraps the value in a JSON object
/// `{"value": 0.5}` and sometimes returns a bare number.  This helper
/// handles both cases.
pub async fn get_f64(client: &MotuClient, path: &str) -> Result<f64> {
    let val = client.get(path).await?;
    // Try the value directly, then fall back to `{"value": ...}` shape.
    val.as_f64()
        .or_else(|| val.get("value").and_then(|v| v.as_f64()))
        // `.ok_or_else` converts `None` → `Err(...)`, like returning an error
        // when a Go type assertion fails.
        .ok_or_else(|| crate::error::MotuError::DeviceError(
            format!("Expected numeric value at '{path}', got: {val}")
        ))
}

/// Read a single leaf value from the datastore and return it as a `bool`.
pub async fn get_bool(client: &MotuClient, path: &str) -> Result<bool> {
    let val = client.get(path).await?;
    // The device uses 0/1 integers for booleans — check that first.
    let n = val.as_f64()
        .or_else(|| val.get("value").and_then(|v| v.as_f64()));
    // `if let Some(n) = ...` unwraps the `Option` — like `if n, ok := ...; ok`.
    if let Some(n) = n {
        return Ok(n != 0.0);
    }
    val.as_bool()
        .or_else(|| val.get("value").and_then(|v| v.as_bool()))
        .ok_or_else(|| crate::error::MotuError::DeviceError(
            format!("Expected boolean value at '{path}', got: {val}")
        ))
}

/// Set a `f64` leaf value in the datastore.
///
/// `serde_json::json!` is a macro that builds a `Value` from a JSON literal —
/// like `json.Marshal(map[string]any{"value": v})` in Go, but checked at
/// compile time.
pub async fn set_f64(client: &MotuClient, path: &str, value: f64) -> Result<()> {
    client.patch(path, serde_json::json!({"value": value})).await
}

/// Set a `bool` leaf value in the datastore, serialised as `0` or `1`.
pub async fn set_bool(client: &MotuClient, path: &str, value: bool) -> Result<()> {
    client.patch(path, serde_json::json!({"value": if value { 1 } else { 0 }})).await
}
