//! Background project sync through a self-hosted, end-to-end-encrypted sync
//! server (see `crates/smaragd-sync-server` and the manual's "Sync" chapter).
//!
//! Unlike `collab` (live, peer-to-peer, one document, no server), sync keeps a
//! whole project identical across a user's own devices via a *blind* server that
//! only stores and relays opaque encrypted blobs. All merging happens here, on the
//! clients, after decryption — every synced file is a CRDT document.
//!
//! - `client` — the blocking `ureq` implementation of the transport, plus
//!   the control-plane calls (create a vault, pair and manage devices).
//! - [`crdt`] — the CRDT document behind one synced markdown file (frontmatter keys
//!   as per-key registers, body as text).
//! - [`crypto`] — passphrase → key derivation (Argon2id) and sealing/opening the
//!   per-update envelope (XChaCha20-Poly1305, random nonce, AAD-bound to the
//!   vault and document).
//! - [`meta_crdt`] — `project.json` as a CRDT: settings, prose, ordering, story cards and
//!   bookmarks merge; per-device fields never sync; paths become stable ids.
//! - [`engine`] — one reconcile pass between a project folder and a vault: capture
//!   local edits, pull and merge remote ones, apply renames/deletes, push.
//! - [`transport`] — the engine's blocking view of the server, so it's testable
//!   against an in-memory fake with several simulated devices.
//! - `pairing` — create a vault, join one with a ticket, list/revoke
//!   devices, leave: the one-off server operations behind the Sync panel.
//! - `runner` — runs the engine on a background thread and reports
//!   [`runner::SyncEvent`]s to the UI.
//! - [`state`] — where the engine keeps its local CRDT state between runs.
//! - [`link`] — the project<->vault pairing (`.smaragd/sync.json`, non-secret) and this
//!   device's credentials (kept outside the project).
//! - [`manifest`] — which documents exist, where they live, and whether they were
//!   deleted (tombstones), itself a CRDT so renames and deletes merge.

pub mod client;
pub mod crdt;
pub mod crypto;
pub mod engine;
pub mod link;
pub mod manifest;
pub mod meta_crdt;
pub mod pairing;
pub mod runner;
pub mod state;
pub mod transport;

#[cfg(feature = "test-support")]
pub mod demo;
#[cfg(any(test, feature = "test-support"))]
pub mod fake;

/// One thing sync did (or tried to do) this session — distinct from
/// `app::sync::SyncState::activity` (the latest pass's own one-line summary), this is a
/// running log the Sync panel's Activity section shows, so an error toast you missed
/// (toasts auto-dismiss) is still there to read afterwards. Mirrors `crate::git::
/// GitActivityEntry`; populated by `app::sync`, rendered by `ui::sync_panel`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncActivityEntry {
    /// Seconds since the Unix epoch, to phrase relative times the same way
    /// `ui::sync_panel::humanize_age` does.
    pub at_unix: u64,
    pub message: String,
    pub outcome: SyncActivityOutcome,
    /// Files this pass actually synced (written, created, renamed to their new name,
    /// or removed) — see `engine::SyncReport::touched_files`. Empty for an entry that
    /// isn't a pass summary (a halt, a conflict copy, a too-large warning).
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncActivityOutcome {
    Success,
    /// Neither a success nor a failure.
    Neutral,
    Error,
}
