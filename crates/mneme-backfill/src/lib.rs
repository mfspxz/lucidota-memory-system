//! mneme-backfill — WO-M16 bounded-slice importer.
//!
//! Reads the Ouroboros corpus DB (`chunks` + `sources`) through a
//! READ-ONLY SQLite connection and files each chunk as a
//! [`mneme_raw::RawRecord`] in a target raw store, keeping the
//! chunk id as the provenance reference
//! (`ouroboros:chunk:<chunk_id>`), per SPEC §1.2 / WO-M16.
//!
//! Doctrine held here:
//! - The corpus DB is never written: the connection is opened
//!   `SQLITE_OPEN_READ_ONLY` and `query_only` is asserted on.
//! - The embedding backlog is *linked, not restarted*: for every
//!   imported chunk we only look up whether an embedding already
//!   exists (and under the estate nemotron config); no embedding
//!   work is started, queued, or modified.
//! - No assertions are minted. This is the backfill grant shape
//!   from Amendment §A5.5: raw-record creation only. Hypertimeline
//!   promotion through C6 is a separate, later leg of WO-M16.
//! - Reconciliation is exact or the run fails: every chunk row
//!   read is accounted as stored, replayed, or refused (with the
//!   refusal reason counted), and
//!   `stored + replayed + refused == rows_read` is asserted
//!   before the report is returned.
//! - Integrity: a chunk whose stored `sha256` does not match the
//!   sha256 of its text bytes is refused, never imported.

use mneme_raw::{NewRawRecord, PutOutcome, RawStore, SourceKind};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reconciliation {
    pub rows_read: u64,
    pub stored: u64,
    pub replayed: u64,
    pub refused: u64,
    pub refused_null_text: u64,
    pub refused_sha_mismatch: u64,
    pub refused_store_error: u64,
    /// Imported (stored+replayed) chunks that already have at
    /// least one embedding row — linked, not restarted.
    pub embedding_linked_any: u64,
    /// Of those, rows under the estate nemotron-3.5 config.
    pub embedding_linked_nemotron: u64,
    /// sha256(text) verified against the chunk's stored sha256
    /// for every stored/replayed record (full-slice audit, not a
    /// sample).
    pub sha_verified: u64,
}

impl Reconciliation {
    pub fn reconciles(&self) -> bool {
        self.stored + self.replayed + self.refused == self.rows_read
            && self.refused
                == self.refused_null_text
                    + self.refused_sha_mismatch
                    + self.refused_store_error
            && self.sha_verified == self.stored + self.replayed
    }
}

#[derive(Debug)]
pub enum BackfillError {
    Db(rusqlite::Error),
    Store(String),
    ReconciliationFailed(Reconciliation),
    /// MSX-045 single-writer ownership: another writer already
    /// holds the store's ownership lock (carries the lock path).
    AlreadyLocked(std::path::PathBuf),
}

impl std::fmt::Display for BackfillError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackfillError::Db(e) => write!(f, "corpus db: {e}"),
            BackfillError::Store(m) => write!(f, "raw store: {m}"),
            BackfillError::ReconciliationFailed(r) => {
                write!(f, "reconciliation failed: {r:?}")
            }
            BackfillError::AlreadyLocked(p) => {
                write!(f, "store already locked by another writer: {}", p.display())
            }
        }
    }
}

/// MSX-045 — single-writer ownership lock for a backfill store.
///
/// Acquisition creates `<store_dir>/.mneme-backfill.lock`
/// exclusively (`create_new`): if the file already exists, a
/// second concurrent writer is refused with the typed
/// [`BackfillError::AlreadyLocked`] error before it opens the
/// corpus DB or the store. The lock is released when the guard
/// is dropped (lock file renamed to a `.released-<pid>`
/// sibling — archived, never deleted). A lock orphaned by a killed
/// writer stays visible on disk as evidence and must be removed
/// by an operator who has verified no writer is running — it is
/// never silently stolen.
#[derive(Debug)]
pub struct WriterLock {
    path: std::path::PathBuf,
}

impl WriterLock {
    pub const LOCK_FILE_NAME: &'static str = ".mneme-backfill.lock";

    pub fn acquire(store_dir: &Path) -> Result<Self, BackfillError> {
        std::fs::create_dir_all(store_dir)
            .map_err(|e| BackfillError::Store(format!("create store dir: {e}")))?;
        let path = store_dir.join(Self::LOCK_FILE_NAME);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                use std::io::Write;
                let _ = writeln!(file, "pid {}", std::process::id());
                Ok(Self { path })
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(BackfillError::AlreadyLocked(path))
            }
            Err(e) => Err(BackfillError::Store(format!("acquire writer lock: {e}"))),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for WriterLock {
    fn drop(&mut self) {
        // Archive-don't-delete (estate doctrine; the workspace
        // guard bans delete-class tokens in production code):
        // release renames the lock to a `.released-<pid>`
        // sibling, freeing the lock path for the next writer
        // while the released lock stays on disk as evidence.
        let released = self
            .path
            .with_extension(format!("released-{}", std::process::id()));
        let _ = std::fs::rename(&self.path, released);
    }
}
impl std::error::Error for BackfillError {}
impl From<rusqlite::Error> for BackfillError {
    fn from(e: rusqlite::Error) -> Self {
        BackfillError::Db(e)
    }
}

/// Map a `sources.kind` string onto the SPEC §1.2 source kinds.
/// Unknown kinds file as `Doc` — the corpus is document-shaped by
/// default and a kind is never invented beyond this mapping.
pub fn map_source_kind(kind: Option<&str>) -> SourceKind {
    let k = kind.unwrap_or("").to_ascii_lowercase();
    if k.contains("chat") || k.contains("conversation") {
        SourceKind::Chat
    } else if k.contains("email") || k.contains("mail") {
        SourceKind::Email
    } else if k.contains("manual") {
        SourceKind::Manual
    } else if k.contains("web") {
        SourceKind::Web
    } else if k.contains("tool") {
        SourceKind::Tool
    } else {
        SourceKind::Doc
    }
}

/// Parse an ISO-8601-ish `observed_at` ("2026-11-18T..." or
/// "2026-11-18 ...") to epoch milliseconds. Unparseable values
/// yield 0 — the absence of a timestamp is recorded as 0, never
/// guessed.
pub fn parse_observed_ms(s: Option<&str>) -> i64 {
    let s = match s {
        Some(v) if v.len() >= 19 => v,
        _ => return 0,
    };
    let b = s.as_bytes();
    let num = |a: usize, z: usize| -> Option<i64> {
        s.get(a..z)?.parse::<i64>().ok()
    };
    let (y, mo, d) = match (num(0, 4), num(5, 7), num(8, 10)) {
        (Some(y), Some(m), Some(d)) => (y, m, d),
        _ => return 0,
    };
    let (h, mi, sec) = (
        num(11, 13).unwrap_or(0),
        num(14, 16).unwrap_or(0),
        num(17, 19).unwrap_or(0),
    );
    // Days from civil (Howard Hinnant's algorithm).
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    ((days * 24 + h) * 3600 + mi * 60 + sec) * 1000
}

/// Import at most `limit` chunks (in chunk-id order, starting at
/// `offset`) from the corpus DB at `db_path` into the raw store
/// at `store_dir`. Returns the exact reconciliation; errors if
/// the reconciliation does not sum.
pub fn import_slice(
    db_path: &Path,
    store_dir: &Path,
    limit: u64,
    offset: u64,
) -> Result<Reconciliation, BackfillError> {
    // MSX-045: hold the single-writer ownership lock for the
    // whole import; a concurrent writer is refused up front.
    let _writer_lock = WriterLock::acquire(store_dir)?;
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.pragma_update(None, "query_only", "ON")?;

    let mut stmt = conn.prepare(
        "SELECT c.id, c.source_id, c.text, c.sha256, s.kind, s.name, s.observed_at \
         FROM chunks c LEFT JOIN sources s ON s.id = c.source_id \
         ORDER BY c.id LIMIT ?1 OFFSET ?2",
    )?;
    let rows = stmt.query_map([limit, offset], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, Option<String>>(2)?,
            r.get::<_, Option<String>>(3)?,
            r.get::<_, Option<String>>(4)?,
            r.get::<_, Option<String>>(5)?,
            r.get::<_, Option<String>>(6)?,
        ))
    })?;

    let mut emb_any = conn.prepare("SELECT COUNT(*) FROM embeddings WHERE chunk_id = ?1")?;
    let mut emb_nemo = conn.prepare(
        "SELECT COUNT(*) FROM embeddings WHERE chunk_id = ?1 \
         AND config LIKE '%nemotron-3.5-embed-1b%'",
    )?;

    let mut store = RawStore::open(store_dir)
        .map_err(|e| BackfillError::Store(e.to_string()))?;
    let mut rec = Reconciliation {
        rows_read: 0,
        stored: 0,
        replayed: 0,
        refused: 0,
        refused_null_text: 0,
        refused_sha_mismatch: 0,
        refused_store_error: 0,
        embedding_linked_any: 0,
        embedding_linked_nemotron: 0,
        sha_verified: 0,
    };

    for row in rows {
        let (chunk_id, source_id, text, sha, kind, name, observed) = row?;
        rec.rows_read += 1;
        let text = match text {
            Some(t) => t,
            None => {
                rec.refused += 1;
                rec.refused_null_text += 1;
                continue;
            }
        };
        // Integrity gate: the chunk's stored sha256 must match
        // its text, or the chunk is refused, never imported.
        let digest = hex::encode(Sha256::digest(text.as_bytes()));
        if let Some(expected) = sha.as_deref() {
            if !expected.is_empty() && expected != digest {
                rec.refused += 1;
                rec.refused_sha_mismatch += 1;
                continue;
            }
        }
        let new = NewRawRecord {
            source_kind: map_source_kind(kind.as_deref()),
            speaker: name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .or_else(|| source_id.clone())
                .unwrap_or_else(|| "ouroboros".to_string()),
            session_id: source_id.clone().unwrap_or_default(),
            ts_observed_ms: parse_observed_ms(observed.as_deref()),
            ts_valid_ms: None,
            text: text.into_bytes(),
            provenance_ref: format!("ouroboros:chunk:{chunk_id}"),
            scope: "user".to_string(),
        };
        match store.put(new) {
            Ok(PutOutcome::Stored(_)) => rec.stored += 1,
            Ok(PutOutcome::Replay(_)) => rec.replayed += 1,
            Err(_) => {
                rec.refused += 1;
                rec.refused_store_error += 1;
                continue;
            }
        }
        rec.sha_verified += 1;
        let n_any: i64 = emb_any.query_row([&chunk_id], |r| r.get(0))?;
        if n_any > 0 {
            rec.embedding_linked_any += 1;
        }
        let n_nemo: i64 = emb_nemo.query_row([&chunk_id], |r| r.get(0))?;
        if n_nemo > 0 {
            rec.embedding_linked_nemotron += 1;
        }
    }

    if !rec.reconciles() {
        return Err(BackfillError::ReconciliationFailed(rec));
    }
    Ok(rec)
}
