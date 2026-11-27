//! MSX-150 — the NIM decider sweep harness.
//!
//! Scores the `hybrid-nim` system over a dev set on a grid
//! of (MNEME_NIM_DECIDER_COS, MNEME_NIM_DECIDER_RATIO)
//! points around the recorded defaults in
//! `hybrid_nim_config()` (cos 0.12, ratio 0.15), and prints
//! the calibration table in the same shape as the hashed
//! arm's recorded dev sweep: answerable top-1, stale-first,
//! wrong retirements (plus predicted/correct supersession
//! pairs and mean recall@10 for context).
//!
//! Discipline:
//! * Dev split only. This harness refuses any set whose
//!   file stem starts with "test" — a frozen set is never
//!   tuned on (SPEC §5.1).
//! * Cache-only by default: MNEME_NIM_CACHE_ONLY=1 is set
//!   for every scored run, so a sweep can never silently
//!   spend NIM API calls. A point whose embeddings are not
//!   all cached fails with the encoder's cache-miss panic,
//!   which is caught and recorded per point. Warm the cache
//!   first with the `warm_nim_cache` example (Live mode,
//!   paced, batched) — that warming step is the only part
//!   of MSX-150 that touches the network, and it is a
//!   separate, explicit act.
//! * `--allow-live` drops the cache-only guard (a miss then
//!   fetches, paced at the encoder's rate). It exists for
//!   completeness; the recorded MSX-150 run does not use it.
//!
//! Usage:
//!   cargo run -j 1 --offline -p mneme-bench \
//!     --example nim_decider_sweep -- <dev.json> \
//!     [--cos 0.06,0.09,0.12,0.15,0.18,0.21] \
//!     [--ratio 0.05,0.08,0.12,0.15,0.20,0.25] \
//!     [--out sweep-results.json] [--allow-live]
//!
//! The knee rule (from the hashed arm's calibration note):
//! highest dev top-1, stale-first below both dev baselines,
//! wrong retirements in single digits. The harness flags
//! the points satisfying the retirement bound, best first;
//! recording the chosen values into `hybrid_nim_config()`
//! and the MSX-150 report is the follow-up human step.

use mneme_bench::dataset::load_set;
use mneme_bench::runner::{mean_recall10, run_set, stale_first_rate};
use std::process::ExitCode;

fn parse_list(args: &[String], flag: &str, default: &[f64]) -> Vec<f64> {
    for w in args.windows(2) {
        if w[0] == flag {
            let v: Vec<f64> = w[1].split(',').filter_map(|s| s.trim().parse().ok()).collect();
            if !v.is_empty() {
                return v;
            }
        }
    }
    default.to_vec()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let set = match args.first() {
        Some(p) if !p.starts_with("--") => p.clone(),
        _ => {
            eprintln!("usage: nim_decider_sweep <dev.json> [--cos a,b,...] [--ratio a,b,...] [--out F] [--allow-live]");
            return ExitCode::FAILURE;
        }
    };
    let stem = set
        .rsplit('/')
        .next()
        .unwrap_or(&set)
        .strip_suffix(".json")
        .unwrap_or("set");
    if stem.starts_with("test") {
        eprintln!("refused: '{set}' is a test split; the decider sweep tunes on the dev split only");
        return ExitCode::FAILURE;
    }
    let scenarios = match load_set(&set) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("load set: {e}");
            return ExitCode::FAILURE;
        }
    };
    let cos_grid = parse_list(&args, "--cos", &[0.06, 0.09, 0.12, 0.15, 0.18, 0.21]);
    let ratio_grid = parse_list(&args, "--ratio", &[0.05, 0.08, 0.12, 0.15, 0.20, 0.25]);
    let allow_live = args.iter().any(|a| a == "--allow-live");
    if !allow_live {
        std::env::set_var("MNEME_NIM_CACHE_ONLY", "1");
    }
    let out_path = args
        .windows(2)
        .find(|w| w[0] == "--out")
        .map(|w| w[1].clone());

    println!(
        "MSX-150 NIM decider sweep over {set}: {} cos x {} ratio = {} points, mode {}",
        cos_grid.len(),
        ratio_grid.len(),
        cos_grid.len() * ratio_grid.len(),
        if allow_live { "LIVE (misses fetch)" } else { "cache-only" }
    );
    println!("cos    ratio  status        top-1 (ans)   stale-first   wrong-ret  pairs (corr/pred)  recall@10");

    let mut results: Vec<serde_json::Value> = Vec::new();
    for &cos in &cos_grid {
        for &ratio in &ratio_grid {
            std::env::set_var("MNEME_NIM_DECIDER_COS", format!("{cos}"));
            std::env::set_var("MNEME_NIM_DECIDER_RATIO", format!("{ratio}"));
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_set(&scenarios, "hybrid-nim", "question")
            }));
            match run {
                Ok(Ok(out)) => {
                    let ans: Vec<_> = out.qs.iter().filter(|q| q.hit10.is_some()).collect();
                    let top1 = ans.iter().filter(|q| q.top1).count();
                    let top1_pct = if ans.is_empty() {
                        0.0
                    } else {
                        100.0 * top1 as f64 / ans.len() as f64
                    };
                    let stale_pct = stale_first_rate(&out.qs).map(|r| 100.0 * r);
                    let r10 = mean_recall10(&out.qs).map(|r| 100.0 * r);
                    println!(
                        "{cos:.2}   {ratio:.2}   ok            {:>5.1}% ({}/{})  {:>10}  {:>10}  {:>7}/{:<7}  {:>8}",
                        top1_pct,
                        top1,
                        ans.len(),
                        stale_pct.map(|s| format!("{s:.1}%")).unwrap_or_else(|| "n/a".into()),
                        out.sup.false_retire,
                        out.sup.correct,
                        out.sup.predicted,
                        r10.map(|s| format!("{s:.1}%")).unwrap_or_else(|| "n/a".into()),
                    );
                    results.push(serde_json::json!({
                        "cos": cos, "ratio": ratio, "status": "ok",
                        "top1_pct": top1_pct, "top1": top1, "answerable": ans.len(),
                        "stale_first_pct": stale_pct,
                        "wrong_retirements": out.sup.false_retire,
                        "pairs_correct": out.sup.correct,
                        "pairs_predicted": out.sup.predicted,
                        "recall10_pct": r10,
                    }));
                }
                Ok(Err(e)) => {
                    println!("{cos:.2}   {ratio:.2}   run error: {e}");
                    results.push(serde_json::json!({
                        "cos": cos, "ratio": ratio, "status": "run-error", "error": e,
                    }));
                }
                Err(panic) => {
                    let msg = panic
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                        .unwrap_or_else(|| "unknown panic".into());
                    let kind = if msg.contains("CacheMiss") || msg.contains("cache-only miss") {
                        "cache-miss (dev embeddings not warmed)"
                    } else {
                        "panic"
                    };
                    println!("{cos:.2}   {ratio:.2}   {kind}: {msg}");
                    results.push(serde_json::json!({
                        "cos": cos, "ratio": ratio, "status": kind, "error": msg,
                    }));
                }
            }
        }
    }

    // Knee candidates among completed points: wrong
    // retirements in single digits, best top-1 first,
    // stale-first as tiebreak (the recorded rule).
    let mut ok: Vec<&serde_json::Value> = results
        .iter()
        .filter(|r| r["status"] == "ok" && r["wrong_retirements"].as_u64().unwrap_or(99) <= 9)
        .collect();
    ok.sort_by(|a, b| {
        b["top1_pct"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["top1_pct"].as_f64().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(
                a["stale_first_pct"]
                    .as_f64()
                    .unwrap_or(100.0)
                    .partial_cmp(&b["stale_first_pct"].as_f64().unwrap_or(100.0))
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
    });
    if let Some(best) = ok.first() {
        println!(
            "knee candidate (retirements <= 9, best top-1): cos {} ratio {} -> top-1 {:.1}%, stale-first {}, wrong retirements {}",
            best["cos"],
            best["ratio"],
            best["top1_pct"].as_f64().unwrap_or(0.0),
            best["stale_first_pct"]
                .as_f64()
                .map(|s| format!("{s:.1}%"))
                .unwrap_or_else(|| "n/a".into()),
            best["wrong_retirements"],
        );
    } else {
        println!("no completed point satisfies the knee rule (either no point ran, or all exceeded 9 wrong retirements)");
    }

    if let Some(path) = out_path {
        let doc = serde_json::json!({
            "set": set,
            "system": "hybrid-nim",
            "mode": "question",
            "cache_only": !allow_live,
            "points": results,
        });
        match std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap_or_default()) {
            Ok(()) => println!("wrote {path}"),
            Err(e) => {
                eprintln!("write {path}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
