# MSX-108 — report

Order (QUEUE-NEXT-1000 Wave 5): "Checkpointed rebuild:
cut the O(chain) rebuild with periodic checkpoint receipts
the rebuild can seed from; replay-after-checkpoint must
agree with full replay."

Acceptance (verbatim): "replay-after-restart test passes
with a checkpoint mid-chain; rebuild time drops against
the benchmark baseline."

Status check (2026-11-24): QUEUED in the board mirror; no
ledger entry; rebuild always replayed from genesis.

What was built (crates/mneme-rail):

- `Rail::write_checkpoint(ts)` appends a `rail_checkpoint`
  receipt to every scope chain, carrying a snapshot of
  the replay state: per-scope coverage counts, the issued
  registry (fingerprint, first_seen_ms, presentations),
  and the seal registry.
- Rebuild now finds the best checkpoint (greatest total
  coverage), seeds state from its snapshot, and applies
  only the post-coverage suffix of each chain. Events at
  or below coverage are still chain-verified on open —
  checkpoints skip replay work, never verification.
- Replay application was factored into one function used
  by both the full and the seeded path, so the two cannot
  drift apart semantically.

Evidence — agreement (functional):

- `cargo test -j 1 --offline -p mneme-rail --test rail_checkpoint`
  → 1 passed. A checkpoint is written mid-chain (after a
  redemption and a budget spend); after restart the spent
  single-use token still refuses as Replay with the
  original first_seen_ms, the grant budget still refuses
  at exactly its limit across the checkpoint boundary
  (UseBudgetExhausted { limit: 2, used: 2 }), post-
  checkpoint activity replays on top of the seed, and a
  second checkpoint at fuller coverage wins.

Evidence — timing (against the MSX-107 baseline, same
binary, same box, debug):

- 10k per scope: baseline median 49,443 ms → checkpointed
  (checkpoint at full coverage) 48,878 / 39,882 / 36,764
  → median 39,882 ms. **Drop: ~19%.**
- The drop is deliberately bounded: chain open + full
  cryptographic verification of every envelope is NOT
  skipped (that is most of the remaining ~40 s), only
  replay application is. A design that skips verification
  would show a bigger number and prove less.
- 100k per scope: the checkpoint WRITE was OOM-killed on
  this box (debug build; snapshot of 200k issued grants
  plus the in-memory chains exceeded available RAM —
  ~1.4 GB free at the time, other lanes resident). No
  checkpoint_id was printed and the two opens that ran
  afterwards were slower than baseline (580,601 /
  691,655 ms under memory pressure), from which no
  checkpoint had landed; the chains themselves stayed
  intact (both opens succeeded). The /tmp fixture store
  was then wiped by the same OOM event, so the landing
  state is inferred from that output, not re-verified.
  Recorded as the mechanism's current scale boundary on
  this box, not papered over: checkpointing is proven at
  10k and functionally at test scale; at 100k the write
  path needs a streaming snapshot before it fits here.

Verdict: EXECUTED — replay-after-restart agreement
TEST-VERIFIED with a mid-chain checkpoint; rebuild time
drop measured at 10k (−19% median); 100k checkpoint write
BLOCKED by box RAM in debug, recorded above with its
exact cause.
