# WO-M16 RECEIPT — Backfill bounded-slice import (Ouroboros corpus)

- **Unit:** WO-M16 (SPEC §4 WO-M16, §1.10) — bounded-slice leg only.
- **Crate:** `crates/mneme-backfill` (lib + `mneme-backfill` CLI).
- **Date:** 2026-11-23 (slice run resumed and completed by the
  never-done-memory hook worker after a 1,673 s stall).

## What happened

The first slice run (2026-11-23T13:42–13:45Z) was interrupted
mid-import: `store/backfill-slice-10000/records.jsonl` held 4,548
records and no report was written. The hook worker re-ran the
idempotent CLI against the same store; replays absorbed the
partial run exactly.

## Slice result (real corpus DB, read-only)

- Source DB: `~/workspace/drive-archive-embed/work/state-2026-11-18.sqlite`
  (opened `SQLITE_OPEN_READ_ONLY`, `query_only` asserted).
- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000
  --limit 10000 --offset 0 --report store/backfill-slice-10000/report.json`
- Exit 0. Report (`store/backfill-slice-10000/report.json`):

| Field | Value |
|---|---|
| rows_read | 10,000 |
| stored | 5,452 |
| replayed | 4,548 |
| refused | 0 (null-text 0, sha-mismatch 0, store-error 0) |
| sha_verified | 10,000 |
| embedding_linked_any | 4,267 |
| embedding_linked_nemotron | 4,266 |

- Reconciliation: stored + replayed + refused = 5,452 + 4,548 + 0
  = 10,000 = rows_read. **Exact.**
- Store check after the run: `records.jsonl` = 10,000 lines.
- Embedding backlog was linked, not restarted: linkage counted
  only; no embedding work queued or modified. No assertions were
  minted (backfill grant shape, Amendment §A5.5: raw-record
  creation only).

## Tests

- `cargo test -p mneme-backfill -j 1 --offline` (hook worker,
  this run): **2 passed / 0 failed** — synthetic-corpus slice
  reconciles exactly (4 stored / 2 refused: 1 sha-mismatch +
  1 null-text), re-run is all replays, bounded limit honoured;
  `parse_observed_ms` vectors pass.

## Status (five statuses, never collapsed)

- Specified Yes · Implemented Yes (importer + CLI) · Tested Yes ·
  Independently verified Partial (hook worker re-ran tests and
  the real slice; not a full census) · Operationally closed No.
- Classification: **IN PROGRESS** — bounded slice proven.

## Remaining for WO-M16 (not done, not claimed)

1. Full-corpus import: 1,100,276 chunks total in the corpus DB;
   10,000 done in this slice. Exact reconciliation required at
   full scale (stored + refused + replayed = 1,100,276).
2. Hypertimeline promotion, node-by-node through C6 with
   per-node provenance resolution.
3. ≥200-assertion sampled span audit (≥99% valid) — applies to
   the promotion leg.
4. Unpromotable-node listing.
5. Embedding backlog still stands at 618,945 blocked chunks
   (EMBEDDING-BACKLOG-2026-11-22.md); drain is throughput-bound
   (~55–60 h at the measured single-worker NIM rate, ~6× less
   under the sanctioned 6-shard shape) and was not run here.

---

## Addendum — slice 2 (offset 10,000), 2026-11-23 (never-done-memory hook worker)

- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000
  --limit 10000 --offset 10000 --report store/backfill-slice-10000/report-offset10000.json`
  (prebuilt binary, corpus DB read-only). Exit 0, 342 s wall under
  heavy box contention (concurrent WO-FIX-5 workspace run).
- Report: rows_read 10,000 = stored 201 + replayed 9,799 +
  refused 0 (null-text 0, sha-mismatch 0, store-error 0);
  sha_verified 10,000; embedding_linked_any 4,563 /
  nemotron 4,561. **Reconciliation exact.**
- The high replay share is content addressing working as
  designed: most chunk rows at this offset duplicate text already
  stored by slice 1 (201 genuinely new records).
- Store check after the run: `records.jsonl` = 20,000 lines
  (10,000 slice 1 + 10,000 slice 2).
- Cumulative: 20,000 / 1,100,276 corpus rows imported with exact
  reconciliation. WO-M16 remains IN PROGRESS — full-corpus import,
  hypertimeline promotion, span audit, and unpromotable listing
  still outstanding. Next slice: offset 20000.

---

## Addendum — slice 3 (offset 20,000), 2026-11-23 (never-done-memory hook worker, stall 709s)

- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000
  --limit 10000 --offset 20000 --report store/backfill-slice-10000/report-offset20000.json`
  (prebuilt binary, corpus DB read-only). Exit 0, ~322 s wall.
- Report: rows_read 10,000 = stored 10,000 + replayed 0 +
  refused 0 (null-text 0, sha-mismatch 0, store-error 0);
  sha_verified 10,000; embedding_linked_any 4,775 /
  nemotron 4,773. **Reconciliation exact.**
- Unlike slice 2 (mostly replays), every row in this offset
  range was genuinely new content — stored 10,000 / replayed 0.
- Store check after the run: `records.jsonl` = 30,000 lines
  (10,000 slice 1 + 10,000 slice 2 + 10,000 slice 3).
- Cumulative: 30,000 / 1,100,276 corpus rows imported with exact
  reconciliation. WO-M16 remains IN PROGRESS — full-corpus import,
  hypertimeline promotion, span audit, and unpromotable listing
  still outstanding. Next slice: offset 30000.
- Note: at this wake the domain was not fully idle — the main
  chat's WO-M06B lane (LME extraction-F1) started 15:42Z
  (ledger seq 17717); it does not touch the monitored files,
  which is why the stall detector fired.

---

## Addendum — slice 4 (offset 30,000), 2026-11-23 (never-done-memory hook worker, stall 1560s)

- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000
  --limit 10000 --offset 30000 --report store/backfill-slice-10000/report-offset30000.json`
  (prebuilt binary, corpus DB read-only). Exit 0, 299 s wall.
- Report: rows_read 10,000 = stored 2,158 + replayed 7,842 +
  refused 0 (null-text 0, sha-mismatch 0, store-error 0);
  sha_verified 10,000; embedding_linked_any 4,827 /
  nemotron 4,689. **Reconciliation exact.**
- The 7,842 replays explain a discrepancy found at wake:
  `records.jsonl` held 37,842 lines before this run (30,000 at
  the slice-3 receipt + 7,842) with no report file and no ledger
  entry — an unreported partial run of this same offset range,
  absorbed idempotently here exactly as slice 1's interrupted
  run was. Its author is **unknown** from the records checked.
- Store check after the run: `records.jsonl` = 40,000 lines
  (30,000 through slice 3 + 7,842 partial + 2,158 this run).
- Cumulative: 40,000 / 1,100,276 corpus rows imported with exact
  reconciliation. WO-M16 remains IN PROGRESS — full-corpus import,
  hypertimeline promotion, span audit, and unpromotable listing
  still outstanding. Next slice: offset 40000.

---

## Addendum — slice 5 (offset 40,000), 2026-11-23 (never-done-memory hook worker, stall 701s)

- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000
  --limit 10000 --offset 40000 --report store/backfill-slice-10000/report-offset40000.json`
  (prebuilt binary, corpus DB read-only). Exit 0, 292 s wall.
- Report: rows_read 10,000 = stored 4,725 + replayed 5,275 +
  refused 0 (null-text 0, sha-mismatch 0, store-error 0);
  sha_verified 10,000; embedding_linked_any 4,904 /
  nemotron 4,151. **Reconciliation exact.**
- The 5,275 replays resolve census 2's open item #2 anomaly:
  the store held 45,275 lines at census time vs 40,000
  receipted — the 5,275-line excess was an unreceipted partial
  run of this same offset range (mtime 2026-11-23 18:01Z),
  absorbed idempotently here exactly as slices 1 and 4 absorbed
  theirs. Author still **unknown** from the records checked;
  no double-count, no loss.
- Store check after the run: `records.jsonl` = 50,000 lines
  (40,000 through slice 4 + 5,275 partial + 4,725 this run).
- Tests re-run by this worker: `cargo test -p mneme-backfill
  -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 50,000 / 1,100,276 corpus rows imported with exact
  reconciliation. WO-M16 remains IN PROGRESS — full-corpus import
  (~1,050,276 rows remain), hypertimeline promotion, ≥200-assertion
  span audit, and unpromotable listing still outstanding.
  Next slice: offset 50000.

## ADDENDUM — Slice 6 (offset 50000), 2026-11-23 ~12:16 PST (main re-run)
The never-done-memory hook worker launched slice 6 but its session was cut off mid-run with no report and no writes (store verified still at 50,000 by main). Main re-ran the slice with the established command. Result: rows_read 10,000 = stored 10,000 + replayed 0 + refused 0; sha_verified 10,000; embedding_linked_any 4,835 / nemotron 3,318. Store records.jsonl = 60,000 lines exactly. Cumulative import: 60,000 / 1,100,276, every slice exactly reconciled. cargo test -p mneme-backfill green (see BUILD-STATE Addendum 6). Next slice: offset 60000.

## ADDENDUM — Slice 7 (offset 60000), 2026-11-23 ~12:38 PST (main re-run)
Same pattern as slice 6: the hook worker launched the slice, its session ended mid-run unwritten (store verified still at 60,000), main re-ran. Result: rows_read 10,000 = stored 10,000 + replayed 0 + refused 0; sha_verified 10,000; embedding_linked_any 4,738 / nemotron 3,171. Store records.jsonl = 70,000 lines exactly. Cumulative import: 70,000 / 1,100,276, slices 1–7 all exactly reconciled. Next slice: offset 70000.

## ADDENDUM — Slice 8 (offset 70000), 2026-11-23 (never-done-memory hook worker, stall 600s)
- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000 --limit 10000 --offset 70000 --report store/backfill-slice-10000/report-offset70000.json` (prebuilt binary, corpus DB read-only). Exit 0, 382 s wall.
- Report: rows_read 10,000 = stored 10,000 + replayed 0 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 4,815 / nemotron 2,620. **Reconciliation exact.**
- Store check after the run: `records.jsonl` = 80,000 lines.
- Tests re-run by this worker: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 80,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–8. WO-M16 remains IN PROGRESS — full-corpus import (~1,020,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 80000.

## ADDENDUM — Slice 9 (offset 80000), 2026-11-23 (never-done-memory hook worker, stall 2520s)
- The slice-9 run itself completed at 2026-11-23T21:32:17Z (report file `store/backfill-slice-10000/report-offset80000.json`) but landed unreceipted — no ledger entry, no receipt addendum, no BUILD-STATE update. This hook worker verified it independently and receipted it here; the run's author is **unknown** from the records checked.
- Report: rows_read 10,000 = stored 2,050 + replayed 7,950 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 4,702 / nemotron 2,535. **Reconciliation exact.**
- The 7,950 replays are the same idempotent-absorption pattern as slices 4/5: content already present in the store was replayed, not double-stored.
- Store check by this worker: `records.jsonl` = 90,000 lines.
- Tests re-run by this worker: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 90,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–9. WO-M16 remains IN PROGRESS — full-corpus import (~1,010,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 90000.

## ADDENDUM — Slice 10 (offset 90000), 2026-11-23 (main chat)
- History: the first slice-10 launch (hook worker session) died unwritten; main re-ran it, and that run was killed by a runtime restart after storing 6,894 of the slice (store found at 96,894 lines, no report file). Main re-ran the identical command; the partial was absorbed idempotently, same pattern as slices 4/5/9. Re-run wall ~497 s, exit 0.
- Report: rows_read 10,000 = stored 3,106 + replayed 6,894 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 4,708 / nemotron 2,490. **Reconciliation exact.**
- Store check after the run: `records.jsonl` = 100,000 lines.
- Tests re-run by main: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 100,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–10. WO-M16 remains IN PROGRESS — full-corpus import (~1,000,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 100000.

## ADDENDUM — Slice 11 (offset 100000), 2026-11-23 (never-done-memory hook worker, stall 600s)
- The slice-11 run was already in flight when this worker woke: started 2026-11-23T22:11Z by another lane (process observed live; author lane not identified from records checked). This worker's own duplicate launch failed cleanly with `database is locked` and wrote nothing. This worker waited for the in-flight run to finish (report file landed 22:24Z), then verified and receipted it here, same pattern as slice 9.
- Report (`store/backfill-slice-10000/report-offset100000.json`): rows_read 10,000 = stored 10,000 + replayed 0 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,049 / nemotron 2,759. **Reconciliation exact.**
- Store check by this worker: `records.jsonl` = 110,000 lines.
- Tests re-run by this worker: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 110,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–11. WO-M16 remains IN PROGRESS — full-corpus import (~990,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 110000.

## ADDENDUM — Slice 11 (offset 100000), 2026-11-23 (main chat)
- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000 --limit 10000 --offset 100000 --report store/backfill-slice-10000/report-offset100000.json` (prebuilt binary, corpus DB read-only). Exit 0, ~797 s wall.
- Report: rows_read 10,000 = stored 10,000 + replayed 0 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,049 / nemotron 2,759. **Reconciliation exact.**
- Store check after the run: `records.jsonl` = 110,000 lines.
- Tests re-run by main: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 110,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–11. WO-M16 remains IN PROGRESS — full-corpus import (~990,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 110000.

## ADDENDUM — Slice 12 (offset 110000), 2026-11-23 (main chat)
- History: the first slice-12 run was killed by a runtime restart before any writes landed (store verified still at 110,000 lines, no report file). Main re-ran the identical command; exit 0, ~2,292 s wall (slower than prior slices — box contention).
- Report: rows_read 10,000 = stored 10,000 + replayed 0 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,003 / nemotron 2,753. **Reconciliation exact.**
- Store check after the run: `records.jsonl` = 120,000 lines.
- Tests re-run by main: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 120,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–12. WO-M16 remains IN PROGRESS — full-corpus import (~980,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 120000.

## ADDENDUM — Slice 13 (offset 120000), 2026-11-24 (never-done-memory hook worker, stall 22699s)
- History: slice 13 was launched by main 2026-11-23T23:34Z (ledger seq 17963) and repeatedly re-launched by hook workers (run logs hook..hook6, one attempt failed `database is locked` at 02:42Z). At this worker's wake the store held 127,138 lines with no report file and no process running — an unreceipted partial of 7,138 rows in this offset range, same pattern as slices 4/5/9/10. This worker re-ran the identical command; exit 0, 392 s wall.
- Command: `mneme-backfill --db <corpus> --store store/backfill-slice-10000 --limit 10000 --offset 120000 --report store/backfill-slice-10000/report-offset120000.json` (prebuilt binary, corpus DB read-only).
- Report: rows_read 10,000 = stored 2,862 + replayed 7,138 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,283 / nemotron 2,992. **Reconciliation exact.** The 7,138 replays match the unreceipted partial exactly; absorbed idempotently, no double-count, no loss. Partial's author unknown from records checked.
- Store check after the run: `records.jsonl` = 130,000 lines.
- Tests re-run by this worker: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 130,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–13. WO-M16 remains IN PROGRESS — full-corpus import (~970,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 130000.

## ADDENDUM — Slice 14 (offset 130000), 2026-11-24 (never-done-memory hook worker, stall 600s)
- The slice-14 run itself completed at 2026-11-24T06:13:47Z (report file `store/backfill-slice-10000/report-offset130000.json`, run log `run-offset130000.log`) but landed unreceipted — no ledger entry, no receipt addendum, no BUILD-STATE update at this worker's wake. This hook worker verified it independently and receipted it here; the run's author is **unknown** from the records checked. Same pattern as slice 9.
- Report: rows_read 10,000 = stored 10,000 + replayed 0 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,202 / nemotron 3,004. **Reconciliation exact.**
- Store check by this worker: `records.jsonl` = 140,000 lines.
- Tests re-run by this worker: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 140,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–14. WO-M16 remains IN PROGRESS — full-corpus import (~960,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 140000 (launched by this worker; addendum follows on completion).

## ADDENDUM — Slice 15 (offset 140000), 2026-11-24 (never-done-memory hook worker, stall 5520s)
- History: slice 15 was launched repeatedly from 2026-11-24T06:31Z onward (run logs `run-offset140000.log`, `…-hook2` through `…-hook8`); earlier launches died unwritten or left partial stores. At this worker's wake the completing run was already in flight (pid 18455, started 08:23Z, observed live in D state; launcher not identified from records checked). This worker waited for it to finish — report file landed 08:40Z — then verified and receipted it here. Same pattern as slices 9/11/14. This worker's mid-run store check read 147,017 lines, consistent with a partial from earlier attempts being absorbed.
- Report (`store/backfill-slice-10000/report-offset140000.json`): rows_read 10,000 = stored 5,851 + replayed 4,149 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,250 / nemotron 2,970. **Reconciliation exact.** The 4,149 replays are the idempotent absorption of earlier partial attempts in this offset range; no double-count, no loss.
- Store check by this worker: `records.jsonl` = 150,000 lines.
- Tests re-run by this worker: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 150,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–15. WO-M16 remains IN PROGRESS — full-corpus import (~950,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 150000 (launched by this worker; addendum follows on completion).

## ADDENDUM — Slice 16 (offset 150000), 2026-11-24 (main chat)
- History: the hardest slice yet. Hook launches at 08:42Z / 08:54Z / 09:11Z died unwritten (0-byte logs); main's detached run (pid 100891, launched 09:32Z) was killed by a service restart mid-slice, leaving 3,018 unreceipted partial rows (store at 153,018); a further hook relaunch (hook10 log) died at birth — no process, no report. Main relaunched the identical command in a tracked foreground exec session (proc_98abaccd89ca); that run completed: exit 0, 3,440 s wall.
- Report (`store/backfill-slice-10000/report-offset150000.json`): rows_read 10,000 = stored 6,982 + replayed 3,018 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,190 / nemotron 2,980. **Reconciliation exact.** The 3,018 replays match the killed run's partial exactly; absorbed idempotently, no double-count, no loss.
- Store check by main: `records.jsonl` = 160,000 lines.
- Tests re-run by main: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 160,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–16. WO-M16 remains IN PROGRESS — full-corpus import (~940,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 160000 (launched by main; addendum follows on completion).

## ADDENDUM — Slice 16 (offset 150000), 2026-11-24 (factory-takeover memory lane)
- History: slice 16 launched by never-done-memory hook worker 2026-11-24T08:42Z (ledger seq 18148, pid 38948); prior attempts died at store 153,018 lines after service restarts, leaving a 3,018-row unreceipted partial in this offset range. At this lane's takeover (10:15Z) a live attempt (pid 4535, launcher not identified from records checked) was in flight in D state at exactly 153,018 lines. This lane did NOT restart it: /proc I/O showed read_bytes advancing monotonically (5.49G → 6.04G over ~20 min) at near-zero CPU — a long I/O-bound read phase under heavy shared-disk contention, not a hang. Writes resumed ~10:43Z (153,018 → 159,946), report landed 10:44:17Z, pid 4535 exited cleanly. Wall time ~57 min vs ~400-500s for earlier slices — disk contention is the binding constraint, recorded not hidden.
- Report (`store/backfill-slice-10000/report-offset150000.json`): rows_read 10,000 = stored 6,982 + replayed 3,018 + refused 0 (null-text 0, sha-mismatch 0, store-error 0); sha_verified 10,000; embedding_linked_any 5,190 / nemotron 2,980. **Reconciliation exact.** The 3,018 replays match the unreceipted partial exactly; absorbed idempotently, no double-count, no loss.
- Store check by this lane: `records.jsonl` = 160,000 lines.
- Tests re-run by this lane: `cargo test -p mneme-backfill -j 1 --offline`: 2 passed / 0 failed.
- Cumulative: 160,000 / 1,100,276 corpus rows imported with exact reconciliation, slices 1–16. WO-M16 remains IN PROGRESS — full-corpus import (~940,276 rows remain), hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing still outstanding. Next slice: offset 160000 (launched by this lane, pid 121852, log run-offset160000.log; addendum follows on completion).
- Embedding backlog unchanged at last receipted count: 618,945 blocked chunks, throughput-bound.
