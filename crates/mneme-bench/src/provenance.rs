//! Dataset provenance ledger (MSX-140).
//!
//! Every dataset the harness loads must carry a sha256 + freeze-date
//! entry in a provenance ledger, and loading refuses on hash mismatch.
//! The ledger is a `provenance.json` file found by walking up from the
//! dataset's directory (the workspace root holds the ledger of record,
//! `~/workspace/memory-system/provenance.json`). Datasets outside any
//! ledger's tree (donor sets, temp fixtures) load unverified — no
//! ledger governs them — but a dataset inside a ledger's tree with no
//! entry, or with a mismatching hash, is refused outright: an
//! unregistered or silently-edited benchmark artifact must never be
//! scored as if it were the frozen one.
//!
//! Ledger shape:
//! ```json
//! { "entries": [ { "path": "blind-estate/v1/test.json",
//!                  "sha256": "<hex>", "frozen_at": "<iso8601>" } ] }
//! ```
//! `path` is relative to the directory containing the ledger.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
struct Ledger {
    entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    path: String,
    sha256: String,
    #[allow(dead_code)]
    frozen_at: String,
}

/// Find the nearest `provenance.json` at or above `dir`.
fn find_ledger(dir: &Path) -> Option<PathBuf> {
    let mut cur: Option<&Path> = Some(dir);
    while let Some(d) = cur {
        let cand = d.join("provenance.json");
        if cand.is_file() {
            return Some(cand);
        }
        cur = d.parent();
    }
    None
}

/// Verify `bytes` (the exact bytes read from `path`) against the
/// governing provenance ledger, if one exists. Refuses (Err) on a
/// missing entry or a hash mismatch.
pub fn verify_dataset(path: &str, bytes: &[u8]) -> Result<(), String> {
    let abs = std::fs::canonicalize(path).map_err(|e| format!("canonicalize {path}: {e}"))?;
    let dir = abs.parent().ok_or("dataset has no parent dir")?;
    let ledger_path = match find_ledger(dir) {
        Some(p) => p,
        None => return Ok(()), // no ledger governs this tree
    };
    let ledger_dir = ledger_path.parent().unwrap().to_path_buf();
    let raw = std::fs::read_to_string(&ledger_path)
        .map_err(|e| format!("read {}: {e}", ledger_path.display()))?;
    let ledger: Ledger = serde_json::from_str(&raw)
        .map_err(|e| format!("parse {}: {e}", ledger_path.display()))?;
    let rel = abs
        .strip_prefix(&ledger_dir)
        .map_err(|_| "dataset outside ledger dir".to_string())?
        .to_string_lossy()
        .replace('\\', "/");
    let entry = ledger
        .entries
        .iter()
        .find(|e| e.path == rel)
        .ok_or_else(|| {
            format!(
                "provenance refusal: no entry for {rel} in {} — unregistered dataset is not loadable",
                ledger_path.display()
            )
        })?;
    let mut h = Sha256::new();
    h.update(bytes);
    let actual = format!("{:x}", h.finalize());
    if actual != entry.sha256 {
        return Err(format!(
            "provenance refusal: sha256 mismatch for {rel}: ledger {}, actual {actual} — the dataset changed after its freeze entry was recorded",
            entry.sha256
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, name: &str, content: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, content).unwrap();
        p
    }

    #[test]
    fn mismatch_and_missing_entry_refuse_match_loads() {
        let base = std::env::temp_dir().join(format!(
            "mneme-provenance-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let set = write(&base, "sets/test.json", "[{\"scenario\":\"x\"}]");
        let bytes = std::fs::read(&set).unwrap();
        let mut h = Sha256::new();
        h.update(&bytes);
        let good = format!("{:x}", h.finalize());
        // No ledger yet: loads (no ledger governs the tree).
        assert!(verify_dataset(set.to_str().unwrap(), &bytes).is_ok());
        // Ledger with the correct hash + freeze date: loads.
        write(
            &base,
            "provenance.json",
            &format!(
                "{{\"entries\":[{{\"path\":\"sets/test.json\",\"sha256\":\"{good}\",\"frozen_at\":\"2026-11-23T10:32:04Z\"}}]}}"
            ),
        );
        assert!(verify_dataset(set.to_str().unwrap(), &bytes).is_ok());
        // Tampered bytes against the same ledger: refused.
        let tampered = b"[{\"scenario\":\"y\"}]".to_vec();
        let err = verify_dataset(set.to_str().unwrap(), &tampered).unwrap_err();
        assert!(err.contains("sha256 mismatch"), "err: {err}");
        // A second dataset with no entry: refused.
        let other = write(&base, "sets/other.json", "[]");
        let err = verify_dataset(other.to_str().unwrap(), b"[]").unwrap_err();
        assert!(err.contains("no entry"), "err: {err}");
        let _ = std::fs::remove_dir_all(&base);
    }
}
