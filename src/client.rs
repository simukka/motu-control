use std::sync::Arc;

use futures_util::Stream;
use reqwest::{Client, StatusCode, header};
use serde_json::Value;

use crate::error::{MotuError, Result};
use crate::mixer::MixerHandle;
use crate::routing::RoutingGrid;

// ── Rust concept: Arc (Atomically Reference Counted) ────────────────────────
//
// Go uses a garbage collector, so sharing a value between goroutines is as
// simple as passing a pointer.  Rust has no GC: the compiler tracks exactly
// who owns each value and frees it when the last owner goes away.
//
// `Arc<T>` gives us *shared ownership* across threads without a GC.  It is a
// heap-allocated `T` with an atomic reference count.  When you `.clone()` an
// `Arc`, you get a new handle to the *same* allocation — the count increments.
// When a handle is dropped the count decrements; the allocation is freed when
// it reaches zero.
//
// `Arc<reqwest::Client>` here is the direct Rust equivalent of embedding a
// `*http.Client` in a Go struct and sharing it between multiple callers.
//
// ── Rust concept: #[derive(Clone, Debug)] ───────────────────────────────────
//
// `#[derive(...)]` asks the compiler to auto-generate trait implementations —
// think of it like `go generate` but built in.
//
//   • `Clone`  — generates an explicit `.clone()` method.  In Go, copying a
//     struct is implicit; in Rust you must be explicit so the compiler can
//     reason about ownership.  Cloning `MotuClient` is cheap: it only bumps
//     the `Arc` reference count.
//
//   • `Debug`  — generates a `{:?}` formatter, like implementing `String()`
//     or `fmt.Stringer` in Go.

/// A client for communicating with a MOTU AVB device over HTTP.
///
/// **Go analogy:** think of this as a Go struct with an embedded `*http.Client`
/// and a base URL field.  The key difference is that in Rust you must call
/// `.clone()` explicitly when you need a second handle; under the hood that
/// clone is cheap (it only increments the `Arc` reference count).
///
/// Because `MotuClient` wraps its state in `Arc`, cloned copies all share the
/// same underlying HTTP connection pool — exactly the same behaviour you would
/// get by passing a `*http.Client` pointer around in Go.
#[derive(Clone, Debug)]
pub struct MotuClient {
    // `Arc<Client>` = shared, thread-safe pointer to the HTTP client.
    // Equivalent to `*http.Client` in a Go struct.
    client: Arc<Client>,
    base_url: String,
}

impl MotuClient {
    // ── Rust concept: `impl` blocks ─────────────────────────────────────────
    //
    // Methods in Rust are defined inside `impl TypeName { ... }` blocks.
    // Go uses `func (c *Client) Method() {}`.
    // Rust uses `fn method(&self) {}` inside `impl Client {}`.
    //
    // `&self`     = immutable borrow of the receiver (like a Go value receiver
    //               or a read-only pointer receiver)
    // `&mut self` = mutable borrow (like a Go pointer receiver that writes)
    // `self`      = takes ownership (the caller can no longer use the value)
    //
    // All methods here use `&self` because mutations go to the *device* over
    // HTTP — the Rust struct itself is never mutated.

    /// Create a new client targeting `host` (e.g. `"192.168.1.10"` or
    /// `"motu-828es.local"`).
    ///
    /// **Go analogy:** equivalent to a constructor function like
    /// `func NewClient(host string) *Client { ... }`.
    ///
    /// `impl Into<String>` means the function accepts anything that can be
    /// converted into a `String` — both `&str` (like a Go `string` literal)
    /// and an owned `String` work, similar to accepting `fmt.Stringer` in Go.
    pub fn new(host: impl Into<String>) -> Self {
        let host = host.into();
        let base_url = format!("http://{host}/datastore");
        Self {
            client: Arc::new(Client::new()),
            base_url,
        }
    }

    /// Return a high-level mixer handle for this device.
    ///
    /// `self.clone()` bumps the `Arc` reference count — it does **not** copy
    /// the HTTP client.  The returned `MixerHandle` shares the same connection
    /// pool as this client.
    pub fn mixer(&self) -> MixerHandle {
        MixerHandle::new(self.clone())
    }

    /// Return a routing grid handle for this device.
    pub fn routing(&self) -> RoutingGrid {
        RoutingGrid::new(self.clone())
    }

    // Private helper — not `pub`, so it is invisible outside this module.
    // Equivalent to an unexported function in Go.
    fn url(&self, path: &str) -> String {
        if path.is_empty() {
            self.base_url.clone()
        } else {
            format!("{}/{}", self.base_url, path.trim_start_matches('/'))
        }
    }

    // ── Rust concept: `async fn` and `.await` ───────────────────────────────
    //
    // Rust's async model is conceptually similar to Go's goroutines, but the
    // mechanics differ:
    //
    //   • In Go, `go fn()` spawns a goroutine and the runtime schedules it.
    //   • In Rust, `async fn` returns a *Future* — a description of work to
    //     do.  Nothing runs until you `.await` it (or spawn it onto a runtime
    //     like tokio).
    //
    // The calling convention therefore looks different:
    //
    //   Go:   val, err := client.Get(path)
    //   Rust: let val = client.get(path).await?;
    //
    // The `?` at the end is equivalent to Go's `if err != nil { return err }`.
    // It unwraps the `Ok(val)` on success, or immediately returns the `Err`
    // variant up the call stack on failure.

    /// Read the entire datastore or a subtree / leaf at `path`.
    ///
    /// `path` is relative to `/datastore`, e.g. `"mix/chan/0/fader"`.
    /// Use `""` to read the entire datastore.
    ///
    /// **Go analogy:**
    /// ```go
    /// func (c *Client) Get(path string) (json.RawMessage, error)
    /// ```
    pub async fn get(&self, path: &str) -> Result<Value> {
        let resp = self
            .client
            .get(self.url(path))
            .send()
            .await? // propagate network errors — like `if err != nil { return nil, err }`
            .error_for_status()?; // propagate 4xx/5xx HTTP errors
        let val = resp.json::<Value>().await?;
        Ok(val)
    }

    /// Read a value and return it together with the current ETag.
    ///
    /// The ETag is an opaque string the device increments on every state
    /// change.  Pass it back via `If-None-Match` to implement long-polling
    /// (see [`subscribe`](Self::subscribe)).
    pub async fn get_with_etag(&self, path: &str) -> Result<(Value, String)> {
        let resp = self
            .client
            .get(self.url(path))
            .send()
            .await?
            .error_for_status()?;

        // `.and_then` on `Option` is like chaining nil-checks in Go:
        //   if v := headers.Get("ETag"); v != "" { ... }
        let etag = resp
            .headers()
            .get(header::ETAG)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("0") // `unwrap_or` = provide a default if None (nil)
            .to_owned();    // `.to_owned()` converts `&str` → `String` (heap copy)

        let val = resp.json::<Value>().await?;
        // Rust functions return the last expression without `return`.
        // Wrapping in `Ok(...)` is like returning `(val, etag), nil` in Go.
        Ok((val, etag))
    }

    /// Set a value at `path` using HTTP PATCH.
    ///
    /// The device accepts form-encoded bodies with a `json` field containing
    /// a JSON object, e.g. `json={"value":0.5}`.
    ///
    /// **Go analogy:**
    /// ```go
    /// func (c *Client) Patch(path string, value any) error
    /// ```
    ///
    /// `Result<()>` is Rust's equivalent of returning only an `error` in Go.
    /// `()` (the unit type) means "no meaningful value on success", like
    /// returning `nil` in a Go function that only signals success or failure.
    pub async fn patch(&self, path: &str, value: Value) -> Result<()> {
        let body = format!("json={}", value);
        self.client
            .patch(self.url(path))
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    // ── Rust concept: Stream ─────────────────────────────────────────────────
    //
    // A `Stream<Item = T>` is the async equivalent of an iterator — it
    // produces values one at a time, asynchronously.
    //
    // **Go analogy:** the closest Go equivalent is a channel used as a
    // generator:
    //
    //   func subscribe(path string) <-chan Result {
    //       ch := make(chan Result)
    //       go func() {
    //           for { ch <- poll() }
    //       }()
    //       return ch
    //   }
    //
    // In Rust, instead of a goroutine + channel, we return a `Stream` which
    // the *caller* drives by calling `.next().await` in a loop.  The
    // `async_stream::try_stream!` macro lets us write that loop with `yield`
    // statements, similar to Python generators.
    //
    // ── Rust concept: `'_` lifetime ─────────────────────────────────────────
    //
    // `+ '_` tells the compiler that the returned stream borrows from `self`
    // and must not outlive it.  Go's GC makes this unnecessary — the runtime
    // keeps objects alive as long as anything references them.  Rust has no GC,
    // so the compiler enforces these relationships at compile time.
    //
    // ── Rust concept: `impl Trait` return type ──────────────────────────────
    //
    // `impl Stream<...>` means "some concrete type that implements the Stream
    // trait, chosen by the compiler".  This is similar to returning an
    // interface in Go (`chan Result` in this analogy) but resolved at compile
    // time with zero runtime overhead.

    /// Subscribe to changes at `path` using ETag long-polling.
    ///
    /// The device holds each request open for up to ~15 seconds and only
    /// responds when its internal ETag changes.  A 304 (Not Modified) means
    /// no change occurred during the window; the stream immediately re-polls.
    /// Callers only ever receive snapshots of *changed* state.
    ///
    /// **Go analogy:**
    /// ```go
    /// func (c *Client) Subscribe(path string) <-chan Result
    /// ```
    ///
    /// Usage (with `tokio::pin!` — see the `watch_changes` example):
    /// ```rust,no_run
    /// # use motu_control::MotuClient;
    /// # use futures_util::StreamExt;
    /// # async fn example() -> motu_control::Result<()> {
    /// let client = MotuClient::new("192.168.1.10");
    /// let stream = client.subscribe("mix/chan/0");
    /// tokio::pin!(stream); // pin the stream to the stack so we can poll it
    /// while let Some(val) = stream.next().await { /* ... */ }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// **Why `tokio::pin!`?**  Rust streams must be in a stable memory
    /// location to be polled.  `tokio::pin!` achieves this on the stack.
    /// Go channels live on the heap and are already "pinned" implicitly.
    pub fn subscribe(&self, path: impl Into<String>) -> impl Stream<Item = Result<Value>> + '_ {
        let path: String = path.into();
        async_stream::try_stream! {
            // Fetch the initial state and emit it immediately so the caller
            // always gets a baseline snapshot before waiting for changes.
            let (mut last_value, mut etag) = self.get_with_etag(&path).await?;
            // `yield` suspends the stream and hands the value to the caller,
            // like sending to a Go channel: `ch <- last_value`.
            yield last_value.clone();

            loop {
                let resp = self
                    .client
                    .get(self.url(&path))
                    // Send the last known ETag so the device can hold the
                    // request until something changes (long-polling).
                    .header(header::IF_NONE_MATCH, &etag)
                    .send()
                    .await?;

                if resp.status() == StatusCode::NOT_MODIFIED {
                    // 304 = nothing changed within the ~15 s window.
                    // Loop immediately to issue the next long-poll.
                    continue;
                }

                resp.error_for_status_ref().map_err(|e| MotuError::Http(e))?;

                etag = resp
                    .headers()
                    .get(header::ETAG)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("0")
                    .to_owned();

                last_value = resp.json::<Value>().await?;
                yield last_value.clone();
            }
        }
    }
}
