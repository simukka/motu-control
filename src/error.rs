use thiserror::Error;

// In Go, errors are typically returned as the last value: `(T, error)`.
// Rust uses a single return type `Result<T, E>` that wraps both the success
// value and the error in one enum.  The `?` operator (used throughout this
// codebase) is shorthand for:
//
//   match result {
//       Ok(v)  => v,           // unwrap and continue
//       Err(e) => return Err(e.into()), // propagate, like `if err != nil { return err }`
//   }
//
// `thiserror` is a code-generation macro library (similar to using
// `go generate` + a template) that automatically implements the standard
// `std::error::Error` trait — equivalent to implementing Go's `error`
// interface — for our enum, based on the `#[error("...")]` annotations.

/// All errors that can be returned by this library.
///
/// In Go you would typically define errors with `errors.New` or custom types
/// implementing `error`. Here we define a closed set of variants in an `enum`.
/// Each variant can carry a payload (e.g. the underlying library error).
///
/// The `#[from]` attribute on `Http` and `Json` automatically generates
/// `impl From<reqwest::Error> for MotuError` and
/// `impl From<serde_json::Error> for MotuError`, which is what lets the `?`
/// operator convert those errors into `MotuError` without boilerplate.
#[derive(Debug, Error)]
pub enum MotuError {
    /// Wraps a network-level error from the HTTP client.
    ///
    /// The `#[from]` attribute means that any `reqwest::Error` is
    /// automatically converted into this variant by the `?` operator —
    /// no manual `if err != nil { return MotuError::Http(err) }` needed.
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// Wraps a JSON serialisation / deserialisation error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// The caller supplied a path that cannot be used with the device.
    ///
    /// The `String` payload holds a human-readable description — similar to
    /// `fmt.Errorf("invalid path: %s", path)` in Go.
    #[error("Invalid datastore path: {0}")]
    InvalidPath(String),

    /// The device returned a value we did not expect.
    #[error("Device error: {0}")]
    DeviceError(String),
}

/// A type alias so every function in this library can write `Result<T>`
/// instead of the more verbose `std::result::Result<T, MotuError>`.
///
/// This is the Rust equivalent of Go's convention of returning `(T, error)` —
/// the error type is baked into the alias, so callers only need to name `T`.
pub type Result<T> = std::result::Result<T, MotuError>;
