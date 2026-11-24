//! mneme-backfill CLI: bounded-slice WO-M16 import.
//! Usage: mneme-backfill --db <corpus.sqlite> --store <dir>
//!        [--limit N] [--offset N] [--report <path>]

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut db: Option<PathBuf> = None;
    let mut store: Option<PathBuf> = None;
    let mut report: Option<PathBuf> = None;
    let mut limit: u64 = 10_000;
    let mut offset: u64 = 0;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--db" => { i += 1; db = Some(PathBuf::from(&args[i])); }
            "--store" => { i += 1; store = Some(PathBuf::from(&args[i])); }
            "--report" => { i += 1; report = Some(PathBuf::from(&args[i])); }
            "--limit" => { i += 1; limit = args[i].parse().expect("--limit must be a number"); }
            "--offset" => { i += 1; offset = args[i].parse().expect("--offset must be a number"); }
            other => { eprintln!("unknown arg: {other}"); std::process::exit(2); }
        }
        i += 1;
    }
    let db = db.expect("--db required");
    let store = store.expect("--store required");
    match mneme_backfill::import_slice(&db, &store, limit, offset) {
        Ok(rec) => {
            let json = serde_json::to_string_pretty(&rec).unwrap();
            println!("{json}");
            if let Some(p) = report {
                std::fs::write(&p, format!("{json}\n")).expect("write report");
            }
        }
        Err(e) => {
            eprintln!("backfill failed: {e}");
            std::process::exit(1);
        }
    }
}
