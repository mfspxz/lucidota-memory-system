//! MSX-128 — 100k-assertion backup/restore drill.
//!
//! Builds a spine store holding exactly N assertions
//! (default 100,000) over one raw record, backs it up
//! (MSX-127 mechanism), restores it into a FRESH
//! directory, and proves: restored assertion count == N
//! exactly, the receipt chain verifies, and the chain
//! head seal is identical to the source's.
//!
//! Usage: drill_100k <workdir> [count] [batch]
//! The workdir is created fresh; the drill refuses to
//! reuse a non-empty one. `batch` (default 0) selects the
//! filing path: 0 files one assertion at a time through
//! `file_assertion` (the MSX-128 baseline path); N > 0
//! files through `file_assertions_batched` in chunks of N
//! (the MSX-128 batched path). The filing phase reports
//! wall time, assertions/s, and the process's
//! /proc/self/io write_bytes delta per assertion, so the
//! before/after write amplification is measured by the
//! same harness on the same box.

use mneme_raw::{NewRawRecord, SourceKind};
use mneme_spine::archive::{restore_archive, write_archive, BACKUP_FORMAT};
use mneme_spine::{AssertionInput, IngestOutcome, Spine};
use ref_graph_store::{State, Term};
use std::path::PathBuf;
use std::time::Instant;

const KEY: [u8; 32] = [0x2a; 32];

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let workdir = PathBuf::from(args.get(1).ok_or("usage: drill_100k <workdir> [count]")?);
    let count: usize = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(100_000);
    let batch: usize = args
        .get(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let src = workdir.join("src");
    let dest = workdir.join("restored");
    if src.exists() {
        return Err(format!("{} already exists — drill needs a fresh workdir", src.display()));
    }
    std::fs::create_dir_all(&src).map_err(|e| e.to_string())?;
    let t0 = Instant::now();
    let mut spine = Spine::open(&src, "msx-128-drill", &KEY).map_err(|e| e.to_string())?;
    let rec = match spine
        .ingest(
            NewRawRecord {
                source_kind: SourceKind::Chat,
                speaker: "drill".into(),
                session_id: "msx128".into(),
                ts_observed_ms: 1_000,
                ts_valid_ms: None,
                text: b"drill corpus record".to_vec(),
                provenance_ref: "drill:msx128".into(),
                scope: "user".into(),
            },
            "t0",
        )
        .map_err(|e| e.to_string())?
    {
        IngestOutcome::Stored(r) => r,
        IngestOutcome::Replay(_) => return Err("fresh store must store".into()),
    };
    let write_bytes = || -> u64 {
        std::fs::read_to_string("/proc/self/io")
            .ok()
            .and_then(|s| {
                s.lines().find_map(|l| {
                    l.strip_prefix("write_bytes: ")
                        .and_then(|v| v.trim().parse::<u64>().ok())
                })
            })
            .unwrap_or(0)
    };
    let wb0 = write_bytes();
    let file_t0 = Instant::now();
    let mk_input = |i: usize| AssertionInput {
        subject: format!("entity-{i}"),
        predicate: "drill_fact".into(),
        object: Term::literal(serde_json::json!(format!("value-{i}"))),
        state: State::Claimed,
        raw_id: rec.id.clone(),
        span: "0..18".into(),
        valid_from_ms: Some(1_000),
    };
    if batch == 0 {
        for i in 0..count {
            let input = mk_input(i);
            spine
                .file_assertion(&input, &format!("t{}", i + 1))
                .map_err(|e| format!("file {i}: {e}"))?;
            if (i + 1) % 10_000 == 0 {
                println!("filed {}/{} in {:.1}s", i + 1, count, t0.elapsed().as_secs_f64());
            }
        }
    } else {
        let mut i = 0;
        while i < count {
            let n = batch.min(count - i);
            let items: Vec<(AssertionInput, String)> =
                (i..i + n).map(|j| (mk_input(j), format!("t{}", j + 1))).collect();
            let refs: Vec<(AssertionInput, &str)> =
                items.iter().map(|(inp, ts)| (inp.clone(), ts.as_str())).collect();
            spine
                .file_assertions_batched(&refs)
                .map_err(|e| format!("file batch at {i}: {e}"))?;
            i += n;
            if i % 10_000 == 0 || i == count {
                println!("filed {}/{} in {:.1}s", i, count, t0.elapsed().as_secs_f64());
            }
        }
    }
    let file_s = file_t0.elapsed().as_secs_f64();
    let wb1 = write_bytes();
    println!("filing_path={}", if batch == 0 { "single".into() } else { format!("batched-{batch}") });
    println!("file_phase_s={file_s:.2}");
    println!("file_assertions_per_s={:.1}", count as f64 / file_s);
    println!("file_write_bytes={}", wb1 - wb0);
    println!(
        "file_write_bytes_per_assertion={:.0}",
        (wb1 - wb0) as f64 / count as f64
    );
    if std::env::var_os("DRILL_FILE_ONLY").is_some() {
        println!("file_only=1 (backup/restore skipped by DRILL_FILE_ONLY)");
        return Ok(());
    }
    let filed = spine.assertion_count().map_err(|e| e.to_string())?;
    println!("source_assertion_count={filed}");
    if filed != count {
        return Err(format!("source count {filed} != {count}"));
    }
    let head_before = spine
        .receipts()
        .last()
        .unwrap()
        .get("seal")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    drop(spine);
    let archive = workdir.join("drill.mneme");
    let manifest = workdir.join("drill-manifest.json");
    let rep = write_archive(&src, &archive, &manifest, BACKUP_FORMAT).map_err(|e| e.to_string())?;
    println!(
        "backup: segments={} chain_height={} head={}",
        rep.segments.len(),
        rep.chain_height,
        rep.chain_head_seal
    );
    let rep2 = restore_archive(&archive, &manifest, &dest).map_err(|e| e.to_string())?;
    println!("restore: head={}", rep2.chain_head_seal);
    let mut restored = Spine::open(&dest, "msx-128-drill", &KEY).map_err(|e| e.to_string())?;
    restored.verify_receipts().map_err(|e| e.to_string())?;
    let restored_count = restored.assertion_count().map_err(|e| e.to_string())?;
    let head_after = restored
        .receipts()
        .last()
        .unwrap()
        .get("seal")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    println!("restored_assertion_count={restored_count}");
    println!("chain_verification=pass");
    println!("head_before={head_before}");
    println!("head_after={head_after}");
    println!("elapsed_s={:.1}", t0.elapsed().as_secs_f64());
    if restored_count != count {
        return Err(format!("restored count {restored_count} != {count} exactly"));
    }
    if head_before != head_after {
        return Err("chain head seal changed across restore".into());
    }
    println!("DRILL PASS");
    Ok(())
}
