//! mneme-raw — MNEME C1, the raw store (WO-M02).
//!
//! Immutable verbatim source records. A [`RawRecord`] preserves
//! the exact bytes it was given (stored hex-encoded, so any byte
//! sequence round-trips exactly), who said it, in which session,
//! when it was observed, what it is valid for, and where it came
//! from (`provenance_ref`). Nothing in a stored record is ever
//! edited: corrections are new records. The id is the sha256 of
//! the canonical content — same record, same id, every run.
//!
//! Persistence is an append-only JSONL file in the store
//! directory (`records.jsonl`), rebuilt into an id index on
//! open. Re-putting identical content is a replay: the stored
//! record is returned and nothing is appended.
//!
//! There is no erasure. The store is append-only: records
//! are never deleted, hidden, or made unreturnable, and an
//! erasure-shaped call is refused with a typed error
//! ([`RawError::ErasureRefused`]). Corrections are new
//! records; supersession lives in the assertion layer and
//! deletes nothing either.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

/// What kind of source a raw record came from (SPEC §1.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Chat,
    Email,
    Doc,
    Tool,
    Web,
    Manual,
}

/// One immutable verbatim record. `text` is the exact byte
/// sequence; it serializes as `text_hex` so the on-disk form is
/// byte-exact for arbitrary content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawRecord {
    /// sha256 of the canonical content (everything but the id).
    pub id: String,
    pub source_kind: SourceKind,
    pub speaker: String,
    pub session_id: String,
    /// When the record was observed, epoch milliseconds.
    pub ts_observed_ms: i64,
    /// What time the record speaks about, epoch milliseconds,
    /// when distinct from observation time.
    pub ts_valid_ms: Option<i64>,
    /// The exact bytes, hex-encoded in serialization.
    #[serde(with = "hex_bytes")]
    pub text: Vec<u8>,
    /// Where this record came from: ledger seq / file path /
    /// message id — the caller's reference vocabulary. Required,
    /// non-empty.
    pub provenance_ref: String,
    /// Owning scope (project / agent / user).
    pub scope: String,
}

mod hex_bytes {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&hex::encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        hex::decode(&s).map_err(serde::de::Error::custom)
    }
}

/// The fields a caller supplies to store a record; the id is
/// derived, never supplied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRawRecord {
    pub source_kind: SourceKind,
    pub speaker: String,
    pub session_id: String,
    pub ts_observed_ms: i64,
    pub ts_valid_ms: Option<i64>,
    pub text: Vec<u8>,
    pub provenance_ref: String,
    pub scope: String,
}

impl NewRawRecord {
    /// Derive the content-hash id: sha256 over the canonical
    /// JSON of the content (serde_json maps are B-tree ordered
    /// in this build graph — the same construction org-033's
    /// `thing_id` uses).
    pub fn content_id(&self) -> String {
        let canonical = serde_json::json!({
            "source_kind": self.source_kind,
            "speaker": self.speaker,
            "session_id": self.session_id,
            "ts_observed_ms": self.ts_observed_ms,
            "ts_valid_ms": self.ts_valid_ms,
            "text_hex": hex::encode(&self.text),
            "provenance_ref": self.provenance_ref,
            "scope": self.scope,
        });
        let bytes = serde_json::to_vec(&canonical).expect("a Value serializes");
        hex::encode(Sha256::digest(&bytes))
    }

    fn validate(&self) -> Result<(), RawError> {
        if self.provenance_ref.trim().is_empty() {
            return Err(RawError::Invalid(
                "provenance_ref must be a non-empty reference; a record without provenance \
                 does not enter the store"
                    .to_string(),
            ));
        }
        if self.scope.trim().is_empty() {
            return Err(RawError::Invalid("scope must be non-empty".to_string()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawError {
    Invalid(String),
    Store(String),
    /// An erasure-shaped call was refused. This store is
    /// append-only and has no delete capability; the named
    /// record is untouched.
    ErasureRefused(String),
}

impl fmt::Display for RawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RawError::Invalid(m) => write!(f, "invalid: {m}"),
            RawError::Store(m) => write!(f, "store: {m}"),
            RawError::ErasureRefused(id) => {
                write!(f, "erasure refused: record {id} is never deleted")
            }
        }
    }
}

impl std::error::Error for RawError {}

/// Outcome of a `put`: a fresh store, or a replay of the record
/// already stored under the same content id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PutOutcome {
    Stored(RawRecord),
    Replay(RawRecord),
}

/// The raw store: an append-only JSONL file in one directory,
/// indexed in memory by content id.
pub struct RawStore {
    dir: PathBuf,
    records: BTreeMap<String, RawRecord>,
}

impl RawStore {
    /// Open (creating if needed) the store in `dir` and rebuild
    /// the index from `records.jsonl`.
    pub fn open(dir: &Path) -> Result<Self, RawError> {
        std::fs::create_dir_all(dir)
            .map_err(|e| RawError::Store(format!("create {}: {e}", dir.display())))?;
        let mut records = BTreeMap::new();
        let log = dir.join("records.jsonl");
        if log.exists() {
            let f = File::open(&log)
                .map_err(|e| RawError::Store(format!("open {}: {e}", log.display())))?;
            for (i, line) in BufReader::new(f).lines().enumerate() {
                let line = line.map_err(|e| RawError::Store(format!("read line {}: {e}", i + 1)))?;
                if line.trim().is_empty() {
                    continue;
                }
                let rec: RawRecord = serde_json::from_str(&line)
                    .map_err(|e| RawError::Store(format!("parse line {}: {e}", i + 1)))?;
                records.insert(rec.id.clone(), rec);
            }
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            records,
        })
    }

    /// Store a record. Identical content already present is a
    /// replay (stored record returned, nothing appended).
    pub fn put(&mut self, new: NewRawRecord) -> Result<PutOutcome, RawError> {
        new.validate()?;
        let id = new.content_id();
        if let Some(existing) = self.records.get(&id) {
            return Ok(PutOutcome::Replay(existing.clone()));
        }
        let rec = RawRecord {
            id: id.clone(),
            source_kind: new.source_kind,
            speaker: new.speaker,
            session_id: new.session_id,
            ts_observed_ms: new.ts_observed_ms,
            ts_valid_ms: new.ts_valid_ms,
            text: new.text,
            provenance_ref: new.provenance_ref,
            scope: new.scope,
        };
        let line = serde_json::to_string(&rec)
            .map_err(|e| RawError::Store(format!("serialize: {e}")))?;
        let log = self.dir.join("records.jsonl");
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .map_err(|e| RawError::Store(format!("open {}: {e}", log.display())))?;
        writeln!(f, "{line}").map_err(|e| RawError::Store(format!("append: {e}")))?;
        f.sync_data()
            .map_err(|e| RawError::Store(format!("sync: {e}")))?;
        self.records.insert(id, rec.clone());
        Ok(PutOutcome::Stored(rec))
    }

    /// Fetch one record by id.
    pub fn get(&self, id: &str) -> Option<RawRecord> {
        self.records.get(id).cloned()
    }

    /// Every record, sorted by id.
    pub fn list(&self) -> Vec<RawRecord> {
        self.records.values().cloned().collect()
    }

    /// Count of records.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Erasure-shaped call: always refused with a typed error.
    /// This store has no delete capability; the record (if
    /// any) is untouched and remains returnable.
    pub fn erase(&mut self, id: &str) -> Result<bool, RawError> {
        Err(RawError::ErasureRefused(id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "mneme-raw-test-{}-{}",
            std::process::id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn sample() -> NewRawRecord {
        NewRawRecord {
            source_kind: SourceKind::Chat,
            speaker: "zack".into(),
            session_id: "s1".into(),
            ts_observed_ms: 1_700_000_000_000,
            ts_valid_ms: None,
            text: "Never eat shellfish, I'm allergic".into(),
            provenance_ref: "msg:42".into(),
            scope: "user".into(),
        }
    }

    #[test]
    fn round_trip_byte_identical_and_replay() {
        let dir = tmpdir("roundtrip");
        let mut store = RawStore::open(&dir).unwrap();
        let rec = match store.put(sample()).unwrap() {
            PutOutcome::Stored(r) => r,
            PutOutcome::Replay(_) => panic!("first put must store"),
        };
        // Exact bytes back, including non-UTF8 content.
        let mut weird = sample();
        weird.text = vec![0x00, 0xff, 0xfe, b'a', 0x80];
        weird.session_id = "s2".into();
        let w = match store.put(weird).unwrap() {
            PutOutcome::Stored(r) => r,
            PutOutcome::Replay(_) => panic!("distinct content must store"),
        };
        assert_eq!(store.get(&w.id).unwrap().text, vec![0x00, 0xff, 0xfe, b'a', 0x80]);
        // Replay: same content, same record, nothing appended.
        match store.put(sample()).unwrap() {
            PutOutcome::Replay(r) => assert_eq!(r.id, rec.id),
            PutOutcome::Stored(_) => panic!("identical content must replay"),
        }
        assert_eq!(store.len(), 2);
        // Restart: index rebuilt from disk, bytes identical.
        drop(store);
        let store2 = RawStore::open(&dir).unwrap();
        assert_eq!(store2.get(&rec.id).unwrap().text, sample().text);
        assert_eq!(store2.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ids_are_content_hashes() {
        let a = sample().content_id();
        assert_eq!(a.len(), 64);
        assert_eq!(a, sample().content_id());
        let mut b = sample();
        b.text = b"different".to_vec();
        assert_ne!(a, b.content_id());
    }

    #[test]
    fn provenance_required() {
        let dir = tmpdir("prov");
        let mut store = RawStore::open(&dir).unwrap();
        let mut bad = sample();
        bad.provenance_ref = "  ".into();
        assert!(store.put(bad).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn erasure_is_refused_and_record_survives() {
        let dir = tmpdir("erase");
        let mut store = RawStore::open(&dir).unwrap();
        let rec = match store.put(sample()).unwrap() {
            PutOutcome::Stored(r) => r,
            _ => panic!(),
        };
        // Erasure-shaped call: typed refusal, record untouched.
        assert!(matches!(
            store.erase(&rec.id),
            Err(RawError::ErasureRefused(_))
        ));
        assert_eq!(store.get(&rec.id).unwrap().text, sample().text);
        assert_eq!(store.len(), 1);
        // Re-import of the same content is an ordinary replay.
        assert!(matches!(
            store.put(sample()),
            Ok(PutOutcome::Replay(_))
        ));
        drop(store);
        let mut store2 = RawStore::open(&dir).unwrap();
        assert_eq!(store2.get(&rec.id).unwrap().text, sample().text);
        assert!(matches!(
            store2.erase(&rec.id),
            Err(RawError::ErasureRefused(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
