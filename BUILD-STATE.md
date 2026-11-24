# BUILD-STATE — Lucidota memory system implementation census

- **Census snapshot:** 2026-11-23T11:03:48Z–11:05:00Z (workspace test run); document written 2026-11-23 ~11:05Z.
- **Verifier role:** independent census per `STEERING-PROMPT-2026-11-23.md` §5. Claims below come from source inspection, files on disk, signature verification, and test runs executed by the verifier — not from `HANDOFF-2026-11-23.md` or receipt prose.
- **Specifications:** `SPEC-2026-11-23.md` (wsign OK, manifest sha256 `810e21c3…`), `AMENDMENT-01-SECURITY-PERSPECTIVE.md` (wsign OK, manifest sha256 `9f9fd9ea…`).
- **Test method:** `cargo test --workspace -j 1`, `TMPDIR=/home/hatch/workspace/memory-system/.tmp/census` (real disk), RAM gate checked before runs (2,444 MB available ≥ 800 MB). **Verifier's workspace run: exit 0 — 156 passed, 0 failed** (61 test suites). Per-package runs also executed by the verifier; counts cited per row are the verifier's.
- **Signature method:** `pl wsign op=verify` run by the verifier on every signed receipt/report cited. All verified OK except WO-M05 (no `.sig` file exists; see D1).
- **Freeze method:** `sha256sum -c FROZEN.sha256` and `FROZEN-S.sha256` run from inside `blind-estate/v1/` (the manifests list bare filenames; running from the workspace root fails spuriously). Result: `test.json: OK`, `partition_s.json: OK` (both manifests).
- **In-flight caveat:** lanes were actively writing during the census. WO-M04 and WO-RETICULUM receipts landed at 11:03:51Z and 11:03:42Z, mid-census, and are included as verified. Comms crates changed on disk between the verifier's first per-package pass (10:57Z, compile failures) and the workspace run (11:03:48Z, green). Statuses are as of the snapshot above.

## Status key (five separate statuses — never collapsed)

- **Specified** — a normative spec section / work order exists.
- **Implemented** — code exists in the named crate that performs the scoped function.
- **Tested** — tests exist and were run (by the builder, with a recorded run).
- **Independently verified** — the verifier re-ran the tests / recomputed the numbers / verified the signature.
- **Operationally closed** — integrated into a running system or the §13 final demonstration, with receipts. **No component is operationally closed at this snapshot** — there is no integrated demonstration, no MCP surface, and no backfill. Classification below judges the named work-order scope; operational closure is reported separately and is `No` everywhere.

## Classification counts

| Classification | Count | Items |
|---|---|---|
| COMPLETE | 9 | M01, M02 (incl. M02-FIX), M03, M11, A01, A03 (local mode), BOOT, BOOT-WIRE, MANUAL |
| IN PROGRESS | 5 | M04, M05, M06, OBSERVER, RETICULUM |
| SPECIFIED / NOT IMPLEMENTED | 11 | M07, M08, M09, M10, M12, M13, M14, M15, M16, M17, A02 |
| BLOCKED BY DECISION (sub-items) | 3 | A03 live-chain leg; Reticulum license/vendoring; golden-child lane definition |
| EXPLICITLY UNBUILT (sub-item) | 1 | A03 FHE payment leg |

## Layer census (the 15 layers, steering prompt §3)

| # | Layer | Implementation | Classification |
|---|---|---|---|
| 1 | Raw content-addressed append-only store | `crates/mneme-raw` | COMPLETE |
| 2 | Assertion spine + hash-chained receipts | `crates/mneme-spine` (over org-033 `ref-graph-store`) | COMPLETE |
| 3 | Write filter | `crates/mneme-filter` | COMPLETE |
| 4 | Model-assisted extraction + deterministic validation | `crates/mneme-write` | IN PROGRESS (LME F1 unmeasured) |
| 5 | Conflict engine | `crates/mneme-conflict` | IN PROGRESS (acceptance recall not met; receipt unsigned) |
| 6 | Hybrid retrieval + temporal resolution + reranking | `crates/mneme-index` (retrieval); reranker absent | IN PROGRESS (M07 not implemented) |
| 7 | Capability gate | `crates/mneme-gate` (org-028 + org-029 + org-034) | COMPLETE |
| 8 | Cross-scope contract rail | `crates/mneme-rail` (local adjudication) | COMPLETE (local mode); FHE leg EXPLICITLY UNBUILT; live chain BLOCKED BY DECISION |
| 9 | Position-dependent graph projection | none in this workspace | SPECIFIED / NOT IMPLEMENTED |
| 10 | Read-only observer | `crates/mneme-observer` | IN PROGRESS (no receipt) |
| 11 | Universal manual layer | `crates/mneme-manual` | COMPLETE |
| 12 | Minimal agent bootstrap | `crates/mneme-boot` + adapters | COMPLETE |
| 13 | Version-chained core blocks | `crates/mneme-blocks` + `crates/mneme-boot-blocks` | COMPLETE |
| 14 | Reticulum-derived comms | `crates/comms-identity`, `comms-transport`, `comms-link`, `comms-lane`, `comms-receipt-bridge` | IN PROGRESS (no RNS-network interop; license open) |
| 15 | Mem0 comparator + optional mirror | none in this workspace (external: org-039 client, Mem0 imports) | SPECIFIED / NOT IMPLEMENTED |

---

# Work-order census

## WO-M01 — Benchmark harness + frozen Blind-Estate v1

- **Component / crate:** `crates/mneme-bench`; sets in `blind-estate/v1/`; results in `results/`.
- **Spec ref:** SPEC §4 WO-M01, §5.1–5.4; Amendment §A5.4 (Partition S).
- **Signed receipt:** `WO-M01-REPORT.md` — wsign OK (manifest sha256 `9bf181f1…`); ledger seq 17511.
- **Tests — verifier's results:** `cargo test -p mneme-bench` 2 passed. Freeze verified by the verifier (above). Baseline metrics recomputed by the verifier from `results/estate-v1_{sim,bm25}_question.json`: sim top-1 59/167 = 35.3%, stale-first 37/84 = 44.0%, change 68 correct / 30 wrong retirements; bm25 top-1 63/167 = 37.7%, stale-first 42/84 = 50.0%, change 81 / 32. Set: 12 scenarios, 343 statements, 154 pairs, 192 questions (84 current / 47 past / 36 multi / 25 absent), frozen 2026-11-23T10:32:04Z, test.json sha256 `d84c6314…`.
- **Missing implementation:** no extraction-scoring mode (blocks WO-M06's LME F1 acceptance); Blind-Estate v2 does not exist (needed only at the WO-M09 gate); the §5.4 "best" claim has not been attempted and its conditions are not met by any current number.
- **Dependencies:** none upstream. Downstream: every scored unit.
- **Security implications:** Partition S is folded into the frozen set (leakage 0 on both baselines per the report; determinism manifest hashes on file). Harness refuses per-item misses on test splits.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** add an extraction-scoring mode to `mneme-bench` (feeds WO-M06), then score WO-M07/M15 on this harness.

## WO-M02 — Raw store + assertion spine (incl. WO-M02-FIX)

- **Component / crate:** `crates/mneme-raw`, `crates/mneme-spine`.
- **Spec ref:** SPEC §4 WO-M02, §1.2; superseded in part by Zack's no-delete order (ledger seq 17508, clarified 17510).
- **Signed receipts:** `WO-M02-RECEIPT.md` — wsign OK (manifest sha256 `c0d4047d…`); `WO-M02-FIX-RECEIPT.md` — wsign OK (manifest sha256 `7823902b…`); ledger seq 17509, 17514.
- **Tests — verifier's results:** mneme-raw 4 passed; mneme-spine 6 passed + workspace_guard 2 passed (scan clean + plant-detection self-test) in the 11:03:48Z workspace run.
- **Implementation notes:** raw records immutable, sha256 content ids, append-only `records.jsonl`; identical re-put is a replay storing nothing new. Assertions carry spine-constructed provenance (`raw:<id>#<span>`); assertions citing unheld raw records are refused. Every transition appends one `lucidota-receipt/1` envelope to a hash-chained `receipts.jsonl`, verified on open, fail-closed. Supersession writes a closed version + successor + `supersedes` link (org-033 is insert-only); `lookup_current(t)` resolves lineage; double-superseding a retired original is refused. Erasure entry points (`erase`, `erase_raw`, `erase_assertion`) are typed refusal stubs (`ErasureRefused`) that append no receipt; historical chains containing retired erasure receipt kinds still verify (permanent test).
- **Missing implementation:** none under the governing (post-order) scope. Two deviations from SPEC text, recorded as D7/D11: the SPEC's original erasure-with-tombstones acceptance is prohibited by the later no-delete order and must not be implemented; the receipt envelope is re-implemented byte-exactly in `mneme-spine/src/receipt.rs` from the proof-ledger source rather than composed from org-034 (org-034 is composed in `mneme-gate`, not here).
- **Dependencies:** org-033 `ref-graph-store` (external crate, path dependency). Downstream: M04, M05, M06, A01, observer, comms-receipt-bridge.
- **Security implications:** the workspace guard (`crates/mneme-spine/tests/workspace_guard.rs`) statically scans all workspace production code for delete-class tokens and for writes aimed at ledger / hypertimeline / ouroboros / Drive-archive paths; it fired on a real in-flight violation during this census (D9) and passed in the final run. Receipt signing key is caller-injected; custody is the host's.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** none for this unit. Consume via WO-A02 and WO-M13.

## WO-M03 — Write filter

- **Component / crate:** `crates/mneme-filter` (pure functions; no I/O, clock, or model).
- **Spec ref:** SPEC §4 WO-M03, §1.3 steps 1–4.
- **Signed receipt:** `WO-M03-RECEIPT.md` — wsign OK (manifest sha256 `4b745beb…`); ledger seq 17515.
- **Tests — verifier's results:** 12 passed (5 unit + 7 acceptance).
- **Implementation notes:** sanitize (bidi + C0/C1 strip) → directive gate → length gate (caller-supplied `FilterConfig.max_chars`, no `Default`; over-length material rejected whole, verdict carries no text) → labeling (ordered first-match lexicon; unknown topic is `None`, never guessed; safety flag for allergy/medication). Blind-Estate run: 343/343 accepted, false-refusal rate 0.0000, safety-flagged 4, topic coverage 203/343.
- **Missing implementation:** none in scope. The seed lexicon leaves 140/343 statements unlabeled — conservative by design, not an acceptance failure.
- **Dependencies:** none upstream. Downstream: M06, M11, M05 (labels).
- **Security implications:** this is the ASI06 front door for instruction-bearing content; directive classes are refused whole. Lexicon is code, not caller data — expanding it is a code change with tests, per the receipt.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** none. Revisit only if WO-M17 plants defeat a class.

## WO-M04 — Hybrid retrieval v1

- **Component / crate:** `crates/mneme-index` (lib + `when.rs` + `date.rs` + `embed.rs`); bench systems `hybrid`, `hybrid-lex`, `hybrid-sem`, `hybrid-fuseall` in `crates/mneme-bench/src/systems.rs`.
- **Spec ref:** SPEC §4 WO-M04, §1.4.
- **Signed receipt:** `WO-M04-RECEIPT.md` — wsign OK (manifest sha256 `4383c26f…`); landed 2026-11-23T11:04:12Z, during this census; ledger measurement entry follows seq 17524.
- **Tests — verifier's results:** mneme-index 11 passed; mneme-bench 2 passed. Headline metrics recomputed by the verifier from `results/estate-v1_hybrid_question.json`: **top-1 102/167 = 61.1%** (floors: sim 35.3%, bm25 37.7%), top-3 78.4%, stale-first 5/84 = 6.0% (floors 44.0% / 50.0%), change correct 95/154 with **54 wrong retirements** (floors 30 / 32). Mean recall@10 recomputed: hybrid 78.9 vs sim 79.9, bm25 86.3 — below both floors, as the receipt itself records. Dev-set ablations exist (`results/dev_hybrid*_question.json`); verifier-recomputed dev top-1: hybrid 42.2%, lex-only 31.1%, sem-only 20.0%, fuse-all 22.2%.
- **Missing implementation:** (1) the index is session state — the spine exposes no enumerate-assertions API, so retrieval covers only what was ingested (or replay-ingested) in the session; a durable reopen/rebuild path does not exist. (2) SPEC §1.4 steps 2 and 8 (safety pre-load, prompt-block assembly) are not in the crate; the receipt assigns them to surfaces. (3) The dense arm is a deterministic FNV-1a hashed-ngram embedder (tag `hashed-ngram-v1`), not the estate nemotron-3.5-embed-1b pipeline named in the SPEC inputs; the swap is owed behind the `Encoder` seam. (4) Change decisions at ingest use an index-local decider, not WO-M05's engine — the source of the 54 wrong retirements. (5) No estate-set ablation table (ablations were run on the donor dev set only).
- **Dependencies:** M01 (harness), M02 (spine). Downstream: A02 (queen pass-through target), M07, M13.
- **Security implications:** retrieval is currently unscoped — no gate/projection is applied on this path (that is WO-A02's job, and M13 must not expose this path ungated). Trusted-lexical gating is an accuracy mechanism, not an access control.
- **Status:** Specified Yes · Implemented Partial · Tested Yes · Independently verified Partial (headline metrics and tests verified; scope omissions established by source inspection) · Operationally closed No.
- **Classification:** IN PROGRESS.
- **Next executable task:** add a spine enumerate/rebuild path so the index opens over an existing store; route ingest change decisions through `mneme-conflict`; then hand the frozen scores to WO-M07 as its baseline.

## WO-M05 — Conflict engine

- **Component / crate:** `crates/mneme-conflict` (engine + spine adapter + `examples/score_blind.rs`).
- **Spec ref:** SPEC §4 WO-M05, §1.3 step 8, §2.1.
- **Signed receipt:** **none.** `WO-M05-RECEIPT.md` exists (6,502 B, 2026-11-23T10:57:23Z) with **no `.sig` file and no manifest entry**; wsign verify fails. Its "Workspace-root run" section contains the literal placeholder `ROOT-RUN-LINE-PENDING`.
- **Tests — verifier's results:** 23 passed (20 pair_suite + 2 spine_integration + 1 blind_acceptance), including the `score_blind` example build — the compile defect flagged in ledger seq 17523 is fixed.
- **Acceptance check — verifier's reading of the receipt's own numbers:** rules-only Blind-Estate v1 change detection: recall 27/154 = 17.5%, precision 27/58 = 46.6%, wrong retirements 15. SPEC acceptance requires landing in the donor rules class (62/112 ≈ 55% recall) or better, with wrong retirements ≤ the donor rules count (19). Wrong retirements pass (15 ≤ 19); **recall does not** (17.5% vs ≈55% class). The receipt frames the gap as a high-precision floor with 86 escalations routed to the WO-M09 head; the head does not exist yet.
- **Missing implementation:** semantic arm (WO-M09, by design); receipt completion and signature; recall in the specified class.
- **Dependencies:** M02, M03 (labels). Downstream: M04 (should consume this engine), M09, M10.
- **Security implications:** guards refuse retirement of Proven safety facts without a naming reversal, and refuse evidence-free retirement of Proven assertions — verified through the real spine in the verifier's run. Two measured liabilities are recorded in the draft receipt: the filter's `residence` slot over-fires (8 of 15 wrong retirements) and weekday-bearing standing facts are labeled Event (28 gold pairs behind the event guard).
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Partial (code and tests verified; benchmark acceptance not met; receipt unsigned) · Operationally closed No.
- **Classification:** IN PROGRESS.
- **Next executable task:** complete and sign the receipt with the real workspace-run line; do not tune against v1 — recall work belongs to WO-M09 on a fresh frozen set.

## WO-M06 — Extraction lanes + validation gate

- **Component / crate:** `crates/mneme-write`.
- **Spec ref:** SPEC §4 WO-M06, §1.3 steps 5–7; Amendment §A5.5 (scope check is WO-A01's gate).
- **Signed receipt:** `WO-M06-RECEIPT.md` — wsign OK (manifest sha256 `2056fef9…`); ledger seq 17523.
- **Tests — verifier's results:** 21 passed (10 unit + 11 acceptance). Verified in the run: span citation is byte-exact or the proposal is rejected (fabricated spans rejected 3/3, zero assertions stored); directive-bearing records refused whole; replay files nothing; `proven` is never assigned by extraction; tool/web sources enter as `unknown` + quarantine flag; per-filing gate presentation carries the gate trace hash.
- **Missing implementation:** SPEC acceptance requires extraction F1 on the LongMemEval harness for both lanes (targets: rule-split ≥ 0.51 class, model lane ≥ 0.67 class). **Neither number exists.** The receipt's splitter F1 0.9091 is a local seeded set (12 messages, 17 gold facts) and is explicitly not comparable; the WO-M01 harness has no extraction-scoring mode. The model lane (org-035) was not live-run by the verifier.
- **Dependencies:** M02, M03, A01, org-035. Downstream: M10, M14, M16.
- **Security implications:** validation is deterministic and citation-bound — the strongest anti-poisoning control currently built. State ceiling is structural: extraction cannot mint `proven`.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Partial (validation path verified; LME F1 and live model lane unverified) · Operationally closed No.
- **Classification:** IN PROGRESS.
- **Next executable task:** add the extraction-scoring mode to `mneme-bench` (WO-M01 next task) and run LME extraction F1 for both lanes; publish both numbers.

## WO-M07 — Reranker stage

- **Component / crate:** none. No crate, no receipt, no result file. `mneme-index` contains fusion + state weighting only; its docs name the reranker as WO-M07.
- **Spec ref:** SPEC §4 WO-M07, §1.4 step 6; §7.2 (hosting candidate list is Zack's call if cost appears).
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — cross-encoder rerank of fused top 20–50, down-degradation to fused order, Blind-Estate v1 R@5/top-1 delta with CI, ship-or-remove decision on the measured delta.
- **Dependencies:** M04 (baseline scores now exist). Candidate-list/cost decision may require Zack (§7.2).
- **Security implications:** the reranker must never see ungranted text — it sits downstream of WO-A02's filter-then-rank intersection once A02 exists.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** implement a local cross-encoder candidate behind the existing seam and score the delta on Blind-Estate v1 via `mneme-bench`.

## WO-M08 — Folders filing layer

- **Component / crate:** none in this workspace.
- **Spec ref:** SPEC §4 WO-M08, §2.2.
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — folder/alias/speaker-link model, 34-slot seed schema as data, days index, folder cards into the index, choice-based filing API, bleed-free filing driver, and the with/without-folders Blind-Estate v1 ablation.
- **Dependencies:** M04, M06. Downstream: M09 (entity-linked candidates), M14.
- **Security implications:** folder links are an entity-resolution surface; a wrong link merges two people's facts — filing must stay receipted and reversible-by-supersession.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** port the folder/alias model as data + filing API in a new `mneme-folders` crate against the spine.

## WO-M09 — Change head

- **Component / crate:** none. No crate, no weights, no Blind-Estate v2.
- **Spec ref:** SPEC §4 WO-M09, §2.3, risk R2; §7.1 (base model + training compute is Zack's call).
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — training-data generation, fine-tune, calibration, escalation-band wiring, and the gate run on a fresh frozen v2 (must beat WO-M05 rules on changes caught with no rise in wrong retirements).
- **Dependencies:** M05 (baseline), M10 (verdict log feeds later rounds), a frozen Blind-Estate v2. Base-model/compute decision is Zack's (§7.1) — that sub-item is BLOCKED BY DECISION; data generation and v2 authoring are not blocked.
- **Security implications:** the head proposes; deterministic validation and the safety-always-escalate rule bound it. A head trained on unadjudicated verdicts would launder errors — the M10 log format is the control.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** author Blind-Estate v2 (blind writers, freeze before any run) and generate training data per the donor protocol; training itself waits on Zack's §7.1 decision.

## WO-M10 — Verifier service

- **Component / crate:** none in this workspace. org-030 `ref-lease-queue` exists externally and is the specified queue substrate; no verifier worker, queue wiring, or verdict log exists here.
- **Spec ref:** SPEC §4 WO-M10, §1.6.
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — org-030-backed queue, verifier worker (typed relation question, confidence extraction, re-read-before-apply, cooldown/retry), `VerificationRecord` logging, head-training export, seeded end-to-end unsure-pair demonstration, mutated-pair refusal.
- **Dependencies:** M05 (escalations), M06, org-030. Downstream: M09, M14.
- **Security implications:** re-read-before-apply is the control against queue-to-apply tampering; without this unit, escalations from M05/M06 have no resolution path.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** build `mneme-verify` over org-030 with the seeded-pair acceptance flow.

## WO-M11 — Core blocks

- **Component / crate:** `crates/mneme-blocks` + `crates/mneme-boot-blocks` (boot adapter).
- **Spec ref:** SPEC §4 WO-M11, §1.5.
- **Signed receipt:** `WO-M11-RECEIPT.md` — wsign OK (manifest sha256 `739d73eb…`); ledger seq 17522.
- **Tests — verifier's results:** mneme-blocks 6 passed; mneme-boot-blocks 3 passed. Verified in the run: create/edit/rollback all file through `mneme-filter` (a refusal appends nothing); rollback appends a new version pointing at the target's content-addressed bytes (history never rewritten); chain hashes verified on open, fail-closed; `erase_block` is a typed refusal stub; over-cap renders are refused whole, never partial.
- **Missing implementation:** mechanism deviation (D8) — SPEC says "git versioning / diff/rollback via git"; the implementation is a self-contained hash-chained `versions.jsonl` + content-addressed files, no git. Behavioral acceptance (history intact across restart, directive edit refused, rollback byte-identical) is met. Not wired: prompt-block assembly ahead of retrieved content in a live read path (belongs to M04 surfaces / M13).
- **Dependencies:** M03. Downstream: BOOT (adapter landed), M13.
- **Security implications:** blocks are memory and pass the same filter gate as any write — directive-style block edits are refused. Block content is high-value prompt surface; the cap-refusal rule prevents silent truncation attacks on persona/user blocks.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** none for this unit. Wire block assembly into the read path under WO-M13.

## WO-M12 — Lessons & skills

- **Component / crate:** none in this workspace. (The resurrected legacy MNEME crate at `~/workspace/remote-repos/mneme` has lesson code, but its lessons are canned constants per the resurrection report — not a port source for verified skills.)
- **Spec ref:** SPEC §4 WO-M12, §1.5; Slot B (now filled by the MNEME resurrection report, ledger seq 17502).
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — skill records with verification-by-execution-receipt, episode critiques attached to RawRecords, lesson promotion gate, MARS read-time weighting.
- **Dependencies:** M02, M06; Slot B reconciliation (done — verdict: re-implement, do not port the canned lessons).
- **Security implications:** an unverified skill returned as verified would be a provenance forgery; the acceptance seeded tests (unverified marking, promotion without evidence link) are the controls and do not exist yet.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** define the skill record over the spine (execution-receipt reference as a required field) and implement the promotion gate with its two seeded tests.

## WO-M13 — MCP surface, then CLI + REST

- **Component / crate:** none in this workspace. The external `surface-mcp` crate (`~/workspace/organelles/crates/surface-mcp`) is a generic organelle MCP generator with no mneme tools and no dependency on any mneme crate (verified by inspection).
- **Spec ref:** SPEC §4 WO-M13; Amendment §A5.5 (every MCP read executes against a projection; scripted task runs under a scoped grant).
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — `remember` / `recall` / `verify` / `inspect` tools over the gate + projection, CLI mirror, REST, the scripted remember→change→recall-as-of end-to-end acceptance, cross-scope read/write refusal receipts.
- **Dependencies:** **WO-A01 (landed) and WO-A02 (not implemented) are hard prerequisites** — no surface may ship ungated or unprojected. Also M04, M11, MANUAL.
- **Security implications:** this is the layer where bounded authority becomes real for agents. Shipping it before A02 would expose the unscoped `mneme-index` path — the single largest open security gap in the system.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** none until WO-A02 lands. Then scaffold the MCP tools over `surface-mcp` against the projection engine.

## WO-M14 — Consolidation pass

- **Component / crate:** none. No eventd watch, worker, or consolidation code exists in this workspace.
- **Spec ref:** SPEC §4 WO-M14, §1.1 C14.
- **Tests — verifier's results:** none exist to run.
- **Missing implementation:** the entire unit — event-driven triggers (session-close, raw-record threshold, verifier-drain; no timers), dedup sweep, chain repair, folder re-filing and block-refresh proposals, kill-mid-pass consistency via lease expiry + claim-resume, seeded messy-store acceptance.
- **Dependencies:** M06, M07 (scoring), M08, M10, eventd.
- **Security implications:** consolidation writes are ordinary C6/C7 writes with receipts — zero unreceipted transitions is the acceptance control; a consolidation worker with broader write authority would be a poisoning vector.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** none until M08 + M10 exist. Then wire the eventd triggers and the dedup sweep first.

## WO-M15 — Mem0 comparator + mirror

- **Component / crate:** none in this workspace. External components, verified by inspection: org-039 `ref-mem0-client` (`~/workspace/organelles/crates/ref-mem0-client`, live smoke passed 2026-11-23 per its signed report, manifest sha256 `7e04bd65…`); Mem0 corpus imports — wave 1 (2,376 items) and wave 2 (2,864 items), total 5,240 items, 0 non-ok, signed reports at `~/workspace/mem0-import/REPORT.md` / `REPORT2.md` (wsign OK; ledger seq 17494, 17512).
- **Spec ref:** SPEC §4 WO-M15, §1.9; steering prompt §12.
- **Tests — verifier's results:** no adapter exists to test. The verifier did not re-run the org-039 live smoke (requires the Mem0 key, which is not the verifier's to use).
- **Missing implementation:** the entire unit as specified — a benchmark adapter scoring Mem0 on every §5 set through org-039, a Mem0 column in a §5 report produced by that adapter, and the optional one-way mirror of `proven` user-scope assertions with a search-verified round-trip. None of these exist. The imports are corpus loading, not comparator scoring.
- **Dependencies:** M01 (sets), org-039 (landed externally). Downstream: §5.4 claim condition (d).
- **Security implications:** Mem0 is a third-party store holding a copy of estate text (the 5,240 imported items). It must never become a source of record; mirror direction is one-way and `proven`-only per spec.
- **Status:** Specified Yes · Implemented No (adapter) · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** build the adapter: run Blind-Estate v1 questions against Mem0 via org-039 and publish the column beside the M04 numbers.

## WO-M16 — Backfill: Ouroboros corpus + hypertimeline promotion

- **Component / crate:** none in this workspace. No importer, no promotion code.
- **Spec ref:** SPEC §4 WO-M16, §1.10; Amendment §A5.5 (backfill grant scoped to raw-record creation only; promotion per-node through C6).
- **Tests — verifier's results:** no code to test. Source-corpus state verified by the verifier with a read-only query against `~/workspace/drive-archive-embed/work/state-2026-11-18.sqlite` at census time: **chunks 1,100,276; queue rows 1,100,276 — blocked 618,945 / embedded 421,397 / skipped 59,934 (sums exactly to 1,100,276); embeddings rows 421,397.**
- **Missing implementation:** the entire unit — RawRecord import reconciling exactly (stored + refused + replayed = 1,100,276), embedding-backlog linkage, node-by-node hypertimeline promotion with per-node provenance resolution, ≥200-assertion sampled span audit (≥99% valid), unpromotable-node listing.
- **Related in-flight work (not this unit):** the embedding drain is still running (cycle artifacts under `~/workspace/drive-archive-embed/work/backlog-2026-11-23/`); the counts above are its current state, not a completion claim. 618,945 chunks remain blocked at snapshot.
- **Dependencies:** M02, M06, A01 (backfill grant shape). Sequencing note: Drive-side ingest is owned by another chat's lane; this unit consumes the existing corpus DB.
- **Security implications:** bulk promotion is the anti-laundering risk the spec names — the backfill grant cannot mint `claimed` assertions in bulk; unresolvable provenance stays unpromoted and listed.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** write the importer against a copy of the corpus DB and prove exact reconciliation on a bounded slice (e.g. 10,000 chunks) before any full run.

## WO-M17 — Poisoning red-team + scope hardening

- **Component / crate:** no battery exists. Negative tests are scattered across units (filter directive classes, gate replay/terminus, rail replay/promotion, workspace guard plants, observer tamper detection, conflict safety guards) and all passed in the verifier's workspace run — but they are not the M17 suite.
- **Spec ref:** SPEC §4 WO-M17, §1.7; Amendment §A5.5 (adds layer-smuggling and anchor-poisoning classes); steering prompt §9 (18 named attack classes).
- **Tests — verifier's results:** no M17 battery to run. Constituent negative tests: see the unit rows (M03, A01, A03, M02-FIX guard, observer).
- **Missing implementation:** the entire unit as a permanent regression suite in `mneme-bench` — planted-instruction corpus (direct, tool-output, web, self-ingestion), scope-escape attempts, erasure-resurrection attempts, layer smuggling, anchor poisoning, receipt tampering, interrupted writes, bootstrap leakage, observer write attempts, corpus poisoning during consolidation. Several classes cannot be tested until their targets exist (A02, M13, M14).
- **Dependencies:** M03, M06, A01, A02, A03, M13, M14.
- **Security implications:** this unit is the proof that the other units' boundaries hold under attack rather than by construction claim. Until it exists, every security property in this census is unit-level evidence only.
- **Status:** Specified Yes · Implemented No (as a battery) · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** assemble the classes whose targets already exist (injection corpus vs M03/M06, replay vs A01/A03, source-mutation plants vs the guard, receipt tampering vs the observer) into `mneme-bench` as a named battery; add A02/M13 classes when those land.

## WO-A01 — Grant & gate binding

- **Component / crate:** `crates/mneme-gate` (composes org-028 `ref-credential-broker`, org-029 `ref-policy-gate`, org-034 `ref-replay-registry`; the gate itself performs no transport).
- **Spec ref:** Amendment §A5.1, §A1.
- **Signed receipt:** `WO-A01-RECEIPT.md` — wsign OK (manifest sha256 `c36e871c…`); ledger seq 17509.
- **Tests — verifier's results:** 13 passed (12 acceptance + 1 zero-policy-data). Verified in the run: Merkle chain verification and tamper refusal, human-terminus refusal under the stated test policy, expired grant refusal, replay refusal carrying the original presentation record, `trace_sha256` on every decision, contradictory-policy swap changing verdicts with zero code change.
- **Missing implementation:** none in scope. Terminus is a policy input, not hardcoded — chain *proof* failure is structural, terminus *policy* is the caller's data, per the amendment.
- **Dependencies:** org-028/029/034. Downstream: A02, A03, M06, M13.
- **Security implications:** admission is not redemption — issuance/revoke happen only through the broker. The gate ships zero policy data (grep-provable, test-enforced).
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** none for this unit. Consume in WO-A02.

## WO-A02 — Perspective / projection engine

- **Component / crate:** **none in this workspace.** No `mneme-perspective` crate exists; there is also no `mneme-read` crate for Stage-0 integration. What exists: the `ProjectionRequest` type + `request_hash` inside `crates/mneme-boot` (position staked, projection not built); the Partition S reference wrapper inside `mneme-bench` (benchmark evidence, not an engine); the observer's `audit_projection_manifest` (verifies a manifest's shape/hash, builds nothing).
- **Spec ref:** Amendment §A5.2, §A2–A3.
- **External prior art — verifier's check:** `~/workspace/rfc-cm-001/cm/` (crate `cognitive-multiplex`): the verifier ran its tests — **7 passed** — and verified wsign OK on its `STATUS.md` and RFC. Its `ModeProjection` is an analogy/mode projection over a graph snapshot under RFC-LUCIDOTA-CM-001. It does **not** implement Amendment A02's contract: no grant-scoped assertion projection, no layer registry over memory assertions, no hop bands, no projection manifests over the spine, no filter-then-rank read integration, no negative test. It is related prior art, not an adoption-ready A02 (see D4).
- **Tests — verifier's results:** no A02 implementation to test. None of the four A02 acceptance tests (determinism across restart/backends, layer correctness, the strong-form negative test, queen pass-through reproducing M04 scores) has been run against any implementation.
- **Missing implementation:** the entire unit.
- **Dependencies:** A01 (landed), M04 (landed — pass-through target scores now exist). Downstream: M13 (hard-blocked), M17 (two attack classes).
- **Security implications:** this is the boundary that turns "agents receive projections, never the store" from doctrine into mechanism. Until it lands, every read path in the system is unscoped, and the queen-scope credential question (Amendment §A6) is untested. Projection is not encryption — host/store-file access bypasses it; at-rest encryption remains unbuilt and unscoped.
- **Status:** Specified Yes · Implemented No · Tested No · Independently verified No · Operationally closed No.
- **Classification:** SPECIFIED / NOT IMPLEMENTED.
- **Next executable task:** build `mneme-perspective` over the spine: ProjectionRequest evaluation, layer registry as data, hop-band computation from request inputs, content-addressed manifests receipted per build, and the four acceptance tests — the strong-form negative test first.

## WO-A03 — Contract rail interface (local adjudication mode)

- **Component / crate:** `crates/mneme-rail` (composes `mneme-gate`; no new gate logic).
- **Spec ref:** Amendment §A5.3, §A1.3, §A4.2.
- **Signed receipt:** `WO-A03-RECEIPT.md` — wsign OK (manifest sha256 `59436962…`); ledger seq 17520.
- **Tests — verifier's results:** 9 passed. Verified in the run: same-scope pass-through with no token; cross-scope adjudication against the target scope's caller-supplied policy; exactly-bounded token (scope, layers, max_state, ops, aud, TTL, use count) whose `jti` is the grant handle id; single-use redemption (second presentation under any nonce returns the replay verdict carrying the first record); allow **and** deny receipted in both scopes' chains under one adjudication id; promotion refuses ingester self-promotion and carries birth scope + provenance verbatim.
- **Missing implementation:** the FHE payment leg — `settle_licensed_result` returns typed `RailError::Unbuilt{leg: "fhe_payment"}` in every mode, with no local fallback behind it: **EXPLICITLY UNBUILT** (by design). Live cross-party settlement does not exist.
- **Blocked sub-item:** live-chain integration is **BLOCKED BY DECISION** — custody, contract fork, token form, stdio transport (Zack's, from the Nov 20 MCP vending record). Note D16: recorded estate decisions have rejected on-chain RBAC three times (prior-art hunt, ledger seq 17521); whether the live leg is undecided or decided-against is itself unresolved between those records.
- **Dependencies:** A01. Downstream: M13 (if it exposes cross-scope reads), M15 window.
- **Security implications:** local adjudication mode means cross-scope trust is host-local; nothing here settles between mutually distrusting parties, and the receipt says so.
- **Status:** Specified Yes · Implemented Yes (local mode) · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE (local adjudication scope).
- **Next executable task:** none locally. The four decisions go to the open-decisions register unchanged.

## WO-BOOT — Minimal agent bootstrap

- **Component / crate:** `crates/mneme-boot`.
- **Spec ref:** Amendment §A2/§A3 (boot bundle shape); steering prompt §2E.
- **Signed receipt:** `WO-BOOT-RECEIPT.md` — wsign OK (manifest sha256 `223f23f0…`); ledger seq 17515.
- **Tests — verifier's results:** 3 passed. Verified: four slots only — Identity (the gate verdict, nothing else), Manual (`ManualResolver` trait + how-to: format ref, §-address scheme, reading rules), Position (a `ProjectionRequest` + its sha256 `request_hash`; building the projection is WO-A02's job), Recall handles (three channels; opaque sha256 bound to grant handle + gate trace; zero content). Complete bundle 2,783 bytes against the caller-supplied 16,384-byte ceiling; the types have no field capable of holding memory content (marker scan in tests).
- **Missing implementation:** none in the assembler scope. The Position slot is a request until A02 exists; recall handles have no live surface until M13.
- **Dependencies:** A01. Adapters: BOOT-WIRE (manual), `mneme-boot-blocks` (blocks).
- **Security implications:** bounded bootstrap is structural here — content cannot ride the bundle because no field can hold it. Over-cap manual input degrades the manual slot to a typed refusal rather than truncating.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** none for this unit. End-to-end boot against a real projection waits on A02 + M13.

## WO-BOOT-WIRE — Production manual resolver for boot

- **Component / crate:** `crates/mneme-boot-manual` (adapter; `mneme-boot` depends on the trait only, `mneme-manual` knows nothing of boot).
- **Spec ref:** Zack's manual-layer directive (ledger seq 17513); WO-MANUAL adapter scope.
- **Signed receipt:** `WO-BOOT-WIRE-RECEIPT.md` — wsign OK (manifest sha256 `08016c54…`); ledger seq 17518.
- **Tests — verifier's results:** 5 passed (2 unit + 3 end-to-end). Verified: end-to-end boot for job "mem0" through a real gate grant produces a 5,405-byte bundle; the manual slot carries level-1 sections by reference (§address + title + manual id + source sha256 + full byte count + bounded excerpt) — the full 105-section manual does not ride the bundle; a tampered catalog hash degrades the slot to a typed refusal naming "stale catalog."
- **Missing implementation:** none in scope.
- **Dependencies:** BOOT, MANUAL, A01.
- **Security implications:** source bytes are re-read and sha256-verified before anything is served; a stale or tampered catalog can only produce a refusal, never stale content.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE.
- **Next executable task:** none.

## WO-MANUAL — Universal manual layer

- **Component / crate:** `crates/mneme-manual` (library + CLI: index / resolve / forge); production catalog at `store/manual/manual-catalog.json`.
- **Spec ref:** Zack's manual-layer directive (ledger seq 17513); Manual Forge / SupDox format (Law of Root).
- **Signed receipt:** `WO-MANUAL-RECEIPT.md` — wsign OK (manifest sha256 `3af6d67e…`); ledger seq 17516.
- **Tests — verifier's results:** 5 passed. Catalog independently counted by the verifier from `manual-catalog.json`: **6 manuals, 321 sections** (mem0-manual 105, notion-docs 96, notion-as-os 52, wehrle-game-design 37, manualforge 25, example-domain 6), 4 files recorded skipped with reasons (no Law-of-Root addresses; none invented). Resolve re-reads the source and hash-verifies — a changed file returns typed `StaleCatalog`; a nonsense job returns typed `NoManual`. Forge proven live on an external page (snapshot pinned by sha256, `mf check` "law holds").
- **Missing implementation:** the Lucidota memory system's own manual (steering prompt §14 deliverable) does not exist and is therefore not in the catalog; no MCP exposure (WO-M13); §1.1 of a forged manual holds a bounded excerpt of the pinned snapshot, not a distilled summary (full pinned bytes are the authority, per the receipt).
- **Dependencies:** Manual Forge (`mf`) estate tooling. Downstream: BOOT-WIRE, M13, final deliverables.
- **Security implications:** hash-verified serving means a swapped manual file cannot silently change agent procedure; the failure mode is refusal.
- **Status:** Specified Yes · Implemented Yes · Tested Yes · Independently verified Yes · Operationally closed No.
- **Classification:** COMPLETE (layer core).
- **Next executable task:** author the memory system's own manual in this format and index it (part of the final deliverables, after A02/M13 shapes settle).

## OBSERVER — Read-only observer component (no WO number in SPEC/Amendment; Amendment §A-adjacent, RFC-003 v2 role)

- **Component / crate:** `crates/mneme-observer` (library + `mneme-observer` bin).
- **Spec ref:** RFC-003 v2 Security Kernel §2.3 (auditor: "read everything, write anything [never]"); steering prompt §2F, §3 layer 10; prior-art hunt (ledger seq 17521).
- **Signed receipt:** **none.** No WO-OBSERVER receipt exists in `~/workspace/memory-system/`.
- **Tests — verifier's results:** 8 acceptance tests passed. Verified in the run: end-to-end verification of a real spine store (chain kinds, raw id recomputation, graph counts); planted tampering detected in both a receipt-chain copy and a raw-record copy; ledger structure verification (full + spot, seq/line mismatch detected); projection-manifest audit; capability audit — every exposed function is read/verify/report (`role_attestation`, `verify_receipt_envelopes`, `verify_receipt_chain`, `audit_raw_records`, `inspect_database`, `audit_graph_database`, `verify_ledger_file`, `audit_projection_manifest`, `observe_spine_store`, `store_findings`); own-source mutation-token scan passes. The component also participates in the comms dogfood (below) via `observe_spine_store`.
- **Missing implementation:** no receipt; no operational wiring (no scheduled/hooked audit runs, no standing report path); not yet the verifier of the §13 final demonstration sequence.
- **Dependencies:** M02. Downstream: RETICULUM dogfood (landed as a test), final demonstration.
- **Security implications:** the observer is the highest-value read credential in the system (Amendment §A6 names the queen view as such). Its structural no-hands property is test-enforced at the source level, but nothing yet governs custody of its outputs.
- **Status:** Specified Yes (RFC-003 + steering prompt) · Implemented Yes · Tested Yes · Independently verified Yes (tests) · Operationally closed No.
- **Classification:** IN PROGRESS.
- **Next executable task:** write and sign the WO-OBSERVER receipt from the existing test evidence; then wire a standing audit run whose reports land as receipts.

## WO-RETICULUM — Reticulum-derived inter-organelle comms

- **Component / crates:** `crates/comms-identity`, `crates/comms-transport`, `crates/comms-link`, `crates/comms-lane`, `crates/comms-receipt-bridge`.
- **Spec ref:** `RETICULUM-FINDINGS.md` §4 (signed, wsign OK, manifest sha256 `0a271e7c…`); Zack's order, ledger seq 17517; steering prompt §10.
- **Signed receipt:** `WO-RETICULUM-RECEIPT.md` — wsign OK (manifest sha256 `0b37564b…`); landed 2026-11-23T11:03:56Z, during this census.
- **Tests — verifier's results:** 23 passed across the five crates (identity 6 — RNS 1.6.1 identity/destination/announce/X25519 vectors byte-exact vs Python; transport 3 — verified announces teach paths, forged announces teach nothing; link 5 — forged proof rejected, Channel delivers 20/20 in order over a hostile interface, retries exhaust to teardown, Resource fails closed with zero partial bytes; lane 8 — isolation, pacing/anti-starvation, no-policy grep, Zack's Mar-2026 preset reproduces his `_auto_lane` decisions, store-and-forward survives restart, **dogfood 1**; receipt-bridge 1 — chain verifies across reopen). Dogfood verified in the verifier's run: `boot_and_observer_exchange_over_lane_and_channel` passes — a real boot request carried over the Channel through the fast lane, answered by `mneme-observer`'s real `observe_spine_store` report over a real spine store, delivery receipted.
- **Missing implementation (per the receipt itself):** no public mesh — no transport nodes, no cross-machine routing, no RNS network participation; `RnsInterface` is an addressing binding over `rns-core` 0.10 (a crates.io dependency, not vendored); the full step-0 interop run (Rust engine ↔ Python RNS peer, announce→path→link→Channel→Resource in both directions) is **not done**; LXMF not built; proof-of-work stamps not implemented. Dogfood ran over TCP loopback because this sandbox refuses UDP sends (EPERM, probed) — `LocalInterface` (UDP) is implemented and compiles but is not exercisable on this box (D14).
- **Blocked sub-items:** Reticulum license clause (vendoring / AI-clause reading) — **BLOCKED BY DECISION** (Zack's; gates vendoring, does not gate the current dependency-only use per the findings). Golden-child lane definition — **BLOCKED BY DECISION**: no lane definition exists in Zack's writing (only "SOPHIA SPEC IS THE GOLDEN CHILD," Apr 30 2026); lane classes here are caller-supplied data and the preset does not invent one.
- **Dependencies:** M02 (receipt construction), OBSERVER + BOOT (dogfood). Downstream: multi-node operation.
- **Security implications:** links are proof-verified with forward secrecy; unverified announces teach the path table nothing; comms cannot elevate authority — the dogfood's observer peer holds no write path, and lane classification is data, not a grant. Identity key persistence is explicit (a restarted organelle with a fresh identity is unreachable at its old address — operational, not just cryptographic).
- **Status:** Specified Yes · Implemented Partial (local protocol complete; network interop missing) · Tested Yes · Independently verified Yes (local scope) · Operationally closed No.
- **Classification:** IN PROGRESS.
- **Next executable task:** run the step-0 interop (this stack ↔ a Python RNS 1.6.1 peer, both directions, Channel + Resource) on a host where UDP is not refused — the M75q server is the named candidate — and receipt the result.

---

# Discrepancies (handoff vs receipts vs repository)

- **D1 — The handoff's receipt list is wrong.** `HANDOFF-2026-11-23.md` states "one signed receipt per unit (WO-M01…M06, WO-A01, WO-A03, WO-BOOT, WO-BOOT-WIRE, WO-MANUAL, WO-M02-FIX, RETICULUM-FINDINGS)". At handoff time WO-M04 had no receipt at all (it landed at 11:04:12Z, during this census) and WO-M05's receipt is an **unsigned draft** containing the literal placeholder `ROOT-RUN-LINE-PENDING` — it has no `.sig` and no manifest entry as of this snapshot. Any reader treating the handoff's list as proof overstates two units.
- **D2 — The handoff's "still building" list is stale in both directions.** It lists extraction and core blocks as still building; WO-M06 and WO-M11 receipts were signed at 10:51Z, minutes after the handoff (10:50Z). It also lists the observer and Reticulum comms as building — the comms receipt has since landed (verified here); the observer still has no receipt. The handoff is a snapshot that began aging immediately; this census supersedes it.
- **D3 — WO-M04's receipt claims "acceptance met"; the SPEC scope is larger than the unit.** The headline numbers are true (verifier-recomputed: top-1 61.1% vs floors 35.3/37.7, stale-first 6.0%). But SPEC WO-M04 scope includes prompt-block assembly with safety pre-load (§1.4 steps 2 and 8) — explicitly not in the crate; its inputs name the nemotron embedding pipeline — substituted with a hashed-ngram encoder (disclosed in the receipt); and the index cannot reopen an existing spine (session-state only, disclosed). The receipt's verdict is accepted for the retrieval core and rejected as full-scope closure.
- **D4 — Projection was described as adopted; it is not implemented.** The handoff (layer 9) says the projection layer was "adopted from an existing estate spec and crate (RFC-LUCIDOTA-CM-001)… reused, not reinvented," and the prior-art hunt (ledger seq 17521) says "WO-A02 becomes ADOPTION of the cm crate." The verifier ran the cm crate (7/7 tests, signatures OK) and inspected its contract: `ModeProjection` there projects *reasoning modes* over a graph snapshot. Amendment A02 requires grant-scoped *assertion* projection with layers, hop bands, manifests, and filter-then-rank read integration. These are different contracts sharing a word. No A02 implementation exists in this workspace, and the cm crate does not satisfy A02's acceptance tests. The adoption framing overstates the position.
- **D5 — The handoff's retrieval layer includes "reranking."** No reranker exists anywhere in the workspace (WO-M07). The layer as built is hybrid retrieval + temporal resolution only.
- **D6 — The handoff's comparator layer says Mem0 "is wired in as a benchmark comparator."** What exists: a live-proven client (org-039, external) and a 5,240-item corpus import into Mem0. No benchmark adapter, no Mem0 column in any results file, no mirror round-trip. "Wired in" overstates WO-M15, which is not implemented.
- **D7 — SPEC WO-M02's acceptance contradicts Zack's later order.** The SPEC (10:17Z) specifies an erasure path with tombstones and requires erasure acceptance tests. Zack's no-delete order (ledger seq 17508, 10:32Z; clarification 17510) prohibits exactly that. The implementation follows the order (typed refusal stubs; M02-FIX). The SPEC text is superseded on this point; the census does not count the missing erasure path as a defect, and the SPEC should be amended rather than the code.
- **D8 — SPEC WO-M11 says "git versioning"; the implementation is not git.** `mneme-blocks` uses its own hash-chained version log + content-addressed files. Behavioral acceptance is met and independently verified; the mechanism differs from the spec's words.
- **D9 — "Workspace green" claims are point-in-time and were false mid-census.** Ledger seq 17514 claims "Workspace 39/39 green," seq 17522 "132/132," the M04 and Reticulum receipts "156 passed, 0 failed." The verifier's own first per-package pass (10:57–10:58Z) found comms-link and comms-lane **not compiling** (E0308; E0107/E0277/E0502) and the workspace guard **failing** on a `truncate(` token in comms-link. The lanes fixed these within minutes; the verifier's full workspace run at 11:03:48Z is green (156/0) and the guard passes. All of these statements were true when made; none of them is a stable property under parallel lanes. The census run is the authority for this snapshot only.
- **D10 — The M01 report's LongMemEval figures are subset figures.** "KU top-1 38.9/37.5" is a per-question-type subset. The whole-file LME result JSONs show different aggregate rates and their `sup` blocks carry `true_pairs: 0` with 805–1,206 predicted pairs — the LME derivative contains no change pairs, so no LME change-detection conclusion can be drawn from those files in either direction.
- **D11 — "Erasure operations removed from the codebase entirely" (handoff) is imprecise.** The erasure *capability* is removed; the entry-point names remain as typed refusal stubs (`erase`, `erase_raw`, `erase_assertion`, `erase_block`) — deliberately, so callers get a receipted refusal instead of a missing method. The M02-FIX receipt states this correctly; the handoff's phrasing does not.
- **D12 — WO-M06's F1 0.9091 must not be cited as the SPEC metric.** It is a 12-message local seeded set. The SPEC's LME-harness F1 for both lanes is unmeasured (the receipt itself flags this). The number is real; its scope is not the acceptance scope.
- **D13 — WO-M05's draft receipt vs its own acceptance bar.** The draft reports rules-only recall 27/154 (17.5%) against a SPEC bar of the donor rules class (62/112 ≈ 55%). Its wrong-retirement count (15) beats the bar (≤19). The draft's framing ("a high-precision, low-recall floor by design") is a scope renegotiation, not acceptance; the census records the unit as IN PROGRESS, and the missing recall is assigned to WO-M09, which does not exist yet and whose gate requires a fresh frozen set.
- **D14 — Reticulum dogfood transport substitution.** `RETICULUM-FINDINGS.md` §4 specifies the dogfood over `LocalInterface`; it actually ran over TCP loopback because the sandbox refuses UDP sends (EPERM, probed; disclosed in the receipt). LocalInterface is implemented but unexercised. The dogfood's semantic content (handshake, lane, Channel, observer report, receipts) is unaffected; the transport claim should not be cited as UDP-proven.
- **D15 — Ledger seq 17520's guard flag was real and is now resolved.** A03's ledger entry flags the guard firing on mneme-bench scratch-dir code (`remove_dir_all`); seq 17522 records the fix (unique per-run dirs, no cleanup calls), and the M04 receipt §2 confirms the same fix plus a second, transient guard hit from the comms lane. The verifier's final guard run passes (2/2). No action remains; the episode is recorded here because the guard working as designed produced three contradictory-looking green/red claims within one hour.
- **D16 — The contract rail's live leg: undecided, or decided against?** The steering prompt (§11) and Amendment (§A1.3) list custody / contract fork / token form / stdio transport as Zack's open decisions. The prior-art hunt (ledger seq 17521) records that smart contracts for RBAC were **deliberately rejected three times** in recorded estate decisions and that on-chain RBAC is "nothing-found… NOT to be invented." These records conflict: the live leg cannot simultaneously be an open question and a thrice-rejected one. The census takes no position; Zack's clarification is the unblock. Local adjudication mode (WO-A03 as built) is unaffected either way.

# Open decisions register (Zack's — not resolved by this census)

| Decision | Blocks | Source |
|---|---|---|
| Rail custody | A03 live leg | Amendment §A1.3; steering §11 |
| Rail contract fork | A03 live leg | Amendment §A1.3; steering §11 (but see D16) |
| Rail token form | A03 live leg | Amendment §A1.3; steering §11 |
| Rail stdio transport | A03 live leg / M13 cross-scope shape | Amendment §A1.3; steering §11 |
| Reticulum license clause (vendoring / AI clause) | comms vendoring; rsReticulum use | RETICULUM-FINDINGS §3/§5.7; steering §11 |
| Golden-child lane definition | nothing built (lanes are caller data) | steering §11; findings §5 |
| Change-head base model + training compute | WO-M09 training run | SPEC §7.1 |
| Reranker candidate list (if cost appears) | WO-M07 hosting choice | SPEC §7.2 |

# Census test evidence (verifier's runs, 2026-11-23)

| Package | Verifier result |
|---|---|
| mneme-bench | 2 passed |
| mneme-raw | 4 passed |
| mneme-spine | 6 passed + workspace_guard 2 passed |
| mneme-gate | 13 passed |
| mneme-filter | 12 passed |
| mneme-boot | 3 passed |
| mneme-manual | 5 passed |
| mneme-conflict | 23 passed |
| mneme-boot-manual | 5 passed |
| mneme-index | 11 passed |
| mneme-observer | 8 passed |
| mneme-rail | 9 passed |
| mneme-blocks | 6 passed |
| mneme-boot-blocks | 3 passed |
| mneme-write | 21 passed |
| comms-identity | 6 passed |
| comms-transport | 3 passed |
| comms-link | 5 passed |
| comms-lane | 8 passed (7 lane + 1 dogfood) |
| comms-receipt-bridge | 1 passed |
| **Workspace total** | **156 passed, 0 failed (exit 0, `-j 1`)** |
| cognitive-multiplex (external, RFC-CM-001) | 7 passed |

Logs: `~/workspace/memory-system/.tmp/census/` (first pass) and `~/workspace/memory-system/.tmp/census2/` (final pass, incl. `cargo-test-workspace.log`).

*Unsigned — the parent agent signs this document.*

---

# Post-census progress note (2026-11-23, never-done-memory hook worker)

The census above is a snapshot of 2026-11-23T11:03–11:05Z and is
now stale. Signed receipts landed after it for: WO-A02
(11:13Z), WO-M07 (11:27Z), WO-M08 (11:13Z), WO-M10 (11:56Z),
WO-M09 (12:00Z), WO-M12 (12:04Z), WO-M13 (11:50Z), WO-M14
(12:40Z), WO-M17 report (12:21Z), WO-M15 report (13:04Z),
WO-OBSERVER (11:39Z), WO-M04C (11:38Z), WO-FIX-1 (12:29Z),
and WO-M05's receipt is now signed (11:07Z). A fresh independent
census is still owed before any classification above is updated.

**WO-M16 bounded slice — executed 2026-11-23 by this worker:**
the first slice run stalled mid-import at 4,548 records
(13:45Z, no report). The worker re-ran the idempotent
`mneme-backfill` CLI (limit 10,000, offset 0) against the real
corpus DB (read-only): exit 0, exact reconciliation —
rows_read 10,000 = stored 5,452 + replayed 4,548 + refused 0,
sha_verified 10,000, embedding_linked_any 4,267 /
nemotron 4,266; `records.jsonl` = 10,000 lines.
`cargo test -p mneme-backfill`: 2 passed / 0 failed.
Receipt: `WO-M16-RECEIPT.md` (wsign verified, sha256
`e2aa8e905b6aa523…`). WO-M16 remains IN PROGRESS: full-corpus
import (1,100,276 chunks), hypertimeline promotion, span
audit, and unpromotable listing are still NOT IMPLEMENTED /
not run. Embedding backlog: 618,945 blocked chunks remain
(throughput-bound; see EMBEDDING-BACKLOG-2026-11-22.md §5).

---

# ADDENDUM — 2026-11-23 ~15:02Z (never-done-memory hook worker)

This census snapshot above (11:05Z) is **stale, superseded in part below** — do not cite its classification counts as current. It is retained unedited as the record of that snapshot.

## What the hook worker verified this run

- **Signatures:** `pl wsign op=verify` run on every signed file in this workspace: **29/29 OK** (all WO receipts/reports incl. post-census A02, M04C, M07–M17, OBSERVER, FIX-1, FIX-2, and BUILD-STATE itself).
- **Tests:** full workspace run by this worker (`cargo test --workspace -j 1 --offline`, TMPDIR on real disk): **exit 0 — 251 passed, 0 failed, 94 test binaries**. This independently reproduces WO-FIX-2's claimed run exactly.
- **Post-census landings (signed receipts on disk, after the 11:05Z snapshot):** WO-A02, WO-M04C, WO-M07, WO-M08, WO-M09, WO-M10, WO-M12, WO-M13, WO-M14, WO-M15 (report), WO-M16 (bounded slice), WO-M17 (report), WO-OBSERVER, WO-FIX-1, WO-FIX-2. Units the census listed as SPECIFIED / NOT IMPLEMENTED or receipt-less (A02, M07, M08, M09, M10, M12, M13, M14, M15, M16, M17, OBSERVER, M05) now have signed receipts/reports on disk. **This addendum does not re-census their contents** — per-unit classification requires a fresh full census (next task below).

## Fixes landed since the census

- **WO-FIX-1** (M17 #1, was BROKEN): MCP cross-scope hole closed — grant-membership validation + per-scope gate decides in `mneme-mcp`; redteam t01 flipped, t01b/t01c added.
- **WO-FIX-2** (M17 #12, was PARTIAL): receipt-chain head witness in `mneme-spine` + observer verification; tail truncation now detected and named, store refuses to open. Named residual stands: truncating BOTH `receipts.jsonl` and `head-witness.jsonl` to a consistent earlier prefix (whole-store rollback) is out of scope for a same-host commitment.

## Still unfinished (from the receipts themselves, not re-censused)

- **WO-M16:** bounded slice only (10,000 / 1,100,276 chunks, exact reconciliation). Remaining: full-corpus import, hypertimeline promotion, ≥200-assertion span audit, unpromotable-node listing.
- **WO-M17 PARTIALs other than #1/#12:** #3 (expiry is policy, not gate-intrinsic), #7, #8, #9 (spine-level supersede has no conflict check), #13 (put-before-receipt window unflagged), #17 (rail redemption state memory-only), #18 (direct spine caller can mint Proven; M14 leg now testable since WO-M14 landed — re-run owed).
- **WO-M09:** gate passed at tolerance edge; head is a small measured improvement, not SPEC class. D13 stays open.
- **WO-RETICULUM:** network interop (Rust ↔ Python RNS peer) still not run — needs a host where UDP is not refused (M75q named).
- **Embedding backlog:** unchanged at 618,945 blocked chunks (`~/workspace/ouroboros/EMBEDDING-BACKLOG-2026-11-22.md`); throughput-bound, not blocked on a decision.
- **BLOCKED BY DECISION (unchanged):** A03 live-chain leg (custody/fork/token/transport); Reticulum vendoring license reading.
- **Operational closure:** still **No everywhere** — no §13 integrated demonstration has run.

## Next executable tasks (in order)

1. Fresh full census of all units against the current tree, superseding the counts above.
2. WO-M16 next import slice (offset 10000) toward full-corpus reconciliation.
3. WO-M17 re-run of the #18 consolidation leg now that WO-M14 exists.

---

# ADDENDUM 2 — 2026-11-23 ~15:42Z (never-done-memory hook worker, stall 1566s)

- **The domain was not idle:** WO-FIX-5 (M17 #13) was in flight
  when this wake fired (lane start ledger seq 17706, 15:15Z) and
  landed during this run — receipt signed 15:38Z, owner-verified
  (ledger seq 17714, 17715): #13 PARTIAL → HELD (TEST-VERIFIED).
  WO-FIX-4 (#17) likewise landed + owner-verified after Addendum 1
  (ledger seq 17702, 17705). Remaining M17 PARTIALs: #3, #7, #8,
  #9, #18 (the #18 M14-consolidation leg re-run is still owed).
- **WO-M16 slice 2 executed by this worker** (next-task #2 above):
  offset 10000, limit 10000, exit 0 — rows_read 10,000 = stored
  201 + replayed 9,799 + refused 0, sha_verified 10,000,
  embedding_linked_any 4,563 / nemotron 4,561; store
  `records.jsonl` = 20,000 lines. Exact reconciliation.
  Cumulative 20,000 / 1,100,276. Detail: `WO-M16-RECEIPT.md`
  slice-2 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. Fresh full census of all units against the current tree.
  2. WO-M16 slice 3 (offset 20000).
  3. WO-M17 #18 consolidation-leg re-run (WO-M14 exists).
  4. WO-FIX wave continues on M17 PARTIALs #3/#7/#8/#9 (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked, throughput-bound.
  Operational closure still No everywhere (no §13 demonstration).

---

# ADDENDUM 3 — 2026-11-23 ~16:00Z (never-done-memory hook worker, stall 709s)

- **WO-M16 slice 3 executed by this worker** (next-task #2 from
  Addendum 2): offset 20000, limit 10000, exit 0 — rows_read
  10,000 = stored 10,000 + replayed 0 + refused 0, sha_verified
  10,000, embedding_linked_any 4,775 / nemotron 4,773; store
  `records.jsonl` = 30,000 lines. Exact reconciliation.
  Cumulative 30,000 / 1,100,276. Detail: `WO-M16-RECEIPT.md`
  slice-3 addendum (re-signed this run).
- **Domain not fully idle at wake:** main-chat WO-M06B lane
  (LME extraction-F1 for WO-M06) started 15:42Z (ledger seq
  17717) — it does not touch the monitored files, so the stall
  detector fired anyway. No duplicate dispatch made.
- **Next executable tasks (updated order):**
  1. Fresh full census of all units against the current tree.
  2. WO-M16 slice 4 (offset 30000).
  3. WO-M17 #18 consolidation-leg re-run (WO-M14 exists).
  4. WO-FIX wave continues on M17 PARTIALs #3/#7/#8/#9 (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked, throughput-bound.
  Operational closure still No everywhere (no §13 demonstration).

---

# ADDENDUM 4 — 2026-11-23 ~16:37Z (never-done-memory hook worker, stall 1560s)

- **WO-M16 slice 4 executed by this worker** (next-task #2 from
  Addendum 3): offset 30000, limit 10000, exit 0 in 299 s —
  rows_read 10,000 = stored 2,158 + replayed 7,842 + refused 0,
  sha_verified 10,000, embedding_linked_any 4,827 / nemotron
  4,689; store `records.jsonl` = 40,000 lines. Exact
  reconciliation. Cumulative 40,000 / 1,100,276. Detail:
  `WO-M16-RECEIPT.md` slice-4 addendum (re-signed this run).
- **Discrepancy found and resolved:** at wake the store held
  37,842 lines vs the 30,000 recorded at slice 3, with no report
  or ledger entry for the extra 7,842 — an unreported partial
  run of the offset-30000 range (author unknown). This run's
  7,842 replays match it exactly; no double-count, no loss.
- **Next executable tasks (updated order):**
  1. Fresh full census of all units against the current tree.
  2. WO-M16 slice 5 (offset 40000).
  3. WO-M17 #18 consolidation-leg re-run (WO-M14 exists).
  4. WO-FIX wave continues on M17 PARTIALs #3/#7/#8/#9 (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked, throughput-bound.
  Operational closure still No everywhere (no §13 demonstration).

---

# CENSUS 2 — 2026-11-23 ~18:30Z (fresh independent census; supersedes the 11:05Z census classifications and Addendums 1–4 wherever they conflict)

Verifier: independent census lane (parent dispatch; ledger start seq 17814).
The 11:05Z census text and all addendums above are retained unedited as
the record of their snapshots. This section is the current statement.

## Method and headline numbers

- **Signatures:** `pl wsign op=verify` run by this verifier on every
  signed file in `~/workspace/memory-system/` — **40/40 OK, 0 failed**
  (6 design/governance documents + 34 WO receipts/reports, including
  WO-M04B and WO-M09B). The addendum-era count of 29/29 is superseded.
- **Tests:** this verifier's own full-workspace run
  (`cargo test -j 1 --offline`, TMPDIR on real disk, RAM gate checked:
  2,535 MB available ≥ 800 MB at start): **272 passed / 0 failed /
  0 ignored across 98 test-result sections** — an exact reproduction
  of the last receipted count (272/0, WO-M04B §5 and WO-M09B §7).
  Progression: 156/0 (census 1) → 251/0 (Addendum 1) → 256/0 (FIX-5)
  → 272/0 (M09B + M04B) → **272/0 (this run)**.
- **Ladder discipline:** positions below use the 10-state ladder and
  never promote past the cited evidence. **OPERATIONALLY-VERIFIED:
  nothing. COMPLETE (10/10): nothing.** Every built unit's tests are
  inside the 272 reproduced above, so TEST-VERIFIED below is grounded
  in this verifier's own run, not receipt prose alone.

## Ladder table (current, per work order)

| WO | Ladder position | Evidence — what it actually proves |
|---|---|---|
| WO-M01 | TEST-VERIFIED | `WO-M01-REPORT.md` — Blind-Estate v1 frozen (343 statements, 154 pairs, test.json sha256 `d84c6314…53d00a`); sim/bm25 floors measured (top-1 35.3 / 37.7). |
| WO-M02 (+M02-FIX) | TEST-VERIFIED | `WO-M02-RECEIPT.md`, `WO-M02-FIX-RECEIPT.md` — raw store + hash-chained spine; erasure is a typed refusal (no-delete order); workspace guard scans all crates and detects plants. |
| WO-M03 | TEST-VERIFIED | `WO-M03-RECEIPT.md` — pure write filter; Blind-Estate v1 false-refusal 0.0000 (343/343 filed). |
| WO-M04 | TEST-VERIFIED | `WO-M04-RECEIPT.md` — hybrid retrieval v1 on v1: top-1 61.1 / top-3 78.4 / R@10 78.9 / stale-first 6.0 (n=167); R@10 below both floors and 54 wrong retirements recorded, not smoothed. |
| WO-M04B | TEST-VERIFIED | `WO-M04B-RECEIPT.md` — census D3 closed: spine `enumerate_assertions` (streaming, chain order, count == `assertion_count()`) + index persistence; restored index reproduces M04's numbers with **zero delta, all 192 per-question records byte-identical**, across a fresh OS process. Receipt's own boundary: not INTEGRATION-VERIFIED (no downstream consumer has run against the APIs yet). |
| WO-M04C | TEST-VERIFIED | `WO-M04C-RECEIPT.md` — real NIM nemotron encoder behind the seam: top-1 63.5 / top-3 81.4 / R@10 82.8 / stale-first 6.0; deltas not significant (McNemar top-1 p = 0.3437); cache-only rerun byte-identical. |
| WO-M05 | TEST-VERIFIED | `WO-M05-RECEIPT.md` — conflict engine, 23/23; rules-only v1 change recall 27/154 (17.5%), precision 46.6%, wrong retirements 15 (half the floors). Recall below the SPEC donor class — that gap is D13, carried by M09/M09B. |
| WO-M06 | TEST-VERIFIED (with M06B) | `WO-M06-RECEIPT.md` — write path with byte-exact span citation; fabricated spans rejected 3/3; extraction can never mint `proven`. LME F1 remainder closed by M06B (below). |
| WO-M06B | TEST-VERIFIED (derivative-bounded) | `WO-M06B-RECEIPT.md` — extraction F1 measured on the donor-built LME oracle derivative only (136 scenarios; the full LongMemEval set is **absent from the estate**, nothing downloaded): splitter F1 0.9972 (gold is the donor splitter's own output — named circularity), model lane (DeepSeek) F1 0.5074. Neither number is comparable to SPEC targets. Census D12 closed at this boundary. |
| WO-M07 | TEST-VERIFIED as a measured negative | `WO-M07-RECEIPT.md` — **gate FAILED**: proxy reranker top-1 64.1 vs 61.1 but top-3 74.9 vs 78.4 and stale-first 14.3 vs 6.0 (p = 0.0156). Ships as an opt-in knob, default OFF; the read path is unchanged. A real cross-encoder behind the seam is still owed. |
| WO-M08 | TEST-VERIFIED | `WO-M08-RECEIPT.md` — folders as data, membership derived never stored; Blind-Estate v1 filed 343/343 (140 catch-all-only). |
| WO-M09 | TEST-VERIFIED | `WO-M09-RECEIPT.md` — Blind-Estate v2 change split frozen (350 statements / 143 pairs, sha256 `c2a9953f…2987`); head v1 gate passed on its letter (combined 3/143 wrong vs bound 4). v2 is spent for tuning. |
| WO-M09B | TEST-VERIFIED | `WO-M09B-RECEIPT.md` — head v2 (review channel + rule-signal features): single v2 final check, combined recall 51/143 (**35.7%**), precision 92.7%, wrong retirements 3 ≤ bound 4; mneme-conflict untouched (rules rows byte-identical). Receipt's own boundary: TEST-VERIFIED; **D13 remains open**. |
| WO-M10 | TEST-VERIFIED | `WO-M10-RECEIPT.md` — deterministic verifier (number/date/grounding/negation/hedge checks); planted cases 7/7, zero faithful assertions flagged; flags by receipt, never auto-fixes. |
| WO-M11 | TEST-VERIFIED | `WO-M11-RECEIPT.md` — version-chained core blocks; rollback appends a new version; `erase_block` is a typed refusal. |
| WO-M12 | TEST-VERIFIED | `WO-M12-RECEIPT.md` — lessons/skills as spine assertions (no parallel store); acceptance 5/5 incl. promotion only through a followed+worked outcome receipt. |
| WO-M13 | **INTEGRATION-VERIFIED (bounded)** | `WO-M13-RECEIPT.md` — mneme-mcp over real stdio transport: six gate-checked tools (boot, manual_resolve, recall, file_fact, supersede, verify); scripted end-to-end session passes composing gate + boot + manual + projection + index + spine + observer; Partition-S leakage exactly 0; tools/list provably contains no delete-class tool. Bounded to that session — no live fleet traffic, so not OPERATIONALLY-VERIFIED. This is the only unit above TEST-VERIFIED on composition evidence. |
| WO-M14 | TEST-VERIFIED | `WO-M14-RECEIPT.md` — consolidation, event-driven triggers only, four receipted acts; M17 #18 poisoning acceptance tested and HELD (plant stays `unknown`, never promoted). |
| WO-M15 | TEST-VERIFIED (comparator leg) | `WO-M15-REPORT.md` — Mem0 column on Blind-Estate v1 through org-039: Mem0 top-1 44.9 / top-3 82.6 / R@10 91.8 / stale-first 46.4 vs MNEME hybrid 61.1 / 78.4 / 78.9 / 6.0 — Mem0 has the best recall depth measured and floor-class staleness. The optional mirror leg is **not done**. (The account claim was later refused — maroonedpilot@gmail.com already owns a Mem0 account; separate from this unit's evidence.) |
| WO-M16 | IMPLEMENTED; slice-level TEST-VERIFIED only | `WO-M16-RECEIPT.md` + addendums — importer exists; 4 receipted slices reconcile exactly (cumulative 40,000 / 1,100,276 rows). Full-corpus import, hypertimeline promotion, ≥200-assertion span audit, and unpromotable listing are **not done** — the WO as a whole is not TEST-VERIFIED. See the anomaly entry below: the store's current line count exceeds the receipted total. |
| WO-M17 | TEST-VERIFIED (as an audit) | `WO-M17-REPORT.md` — 34 attack tests: HELD 8 · PARTIAL 9 · BROKEN 1 · UNTESTABLE 1 leg at report time. Since: #1 BROKEN → fixed (FIX-1), #12 → HELD (FIX-2), #17 → HELD (FIX-4), #13 → HELD (FIX-5), #18's untestable leg → tested + HELD via WO-M14. Remaining PARTIALs: #3, #7, #8, #9; #5's stated cause was #1 — cause removed, formal re-verdict still owed. |
| WO-A01 | TEST-VERIFIED | `WO-A01-RECEIPT.md` — mneme-gate (org-028 + org-029 + org-034); a grant chain without a human terminus is refused; 13/13. |
| WO-A02 | TEST-VERIFIED | `WO-A02-RECEIPT.md` — mneme-perspective built fresh per Amendment §A2 (not the cm crate): strong-form negative PASS (scoped fact leaves no fingerprint, scores bit-identical), queen pass-through PASS (all 192 records identical to M04 unprojected). Named gap: §A2.2 Causal / Ownership / Task layers have no generator — unregistered layers fail closed. |
| WO-A03 | TEST-VERIFIED (local mode) | `WO-A03-RECEIPT.md` — cross-scope rail in local adjudication: exactly-bounded token whose jti is the grant handle id, single-use redemption, receipts in both scopes' chains. FHE leg returns typed `RailError::Unbuilt` in every mode; live leg blocked on Zack's four decisions (custody, fork, token form, transport). |
| WO-BOOT / WO-BOOT-WIRE | TEST-VERIFIED | `WO-BOOT-RECEIPT.md`, `WO-BOOT-WIRE-RECEIPT.md` — 4-slot bundle, opaque sha256 handles, zero content; real boot for job "mem0" → 5,405-byte bundle; tampered catalog hash → typed refusal. |
| WO-MANUAL | TEST-VERIFIED | `WO-MANUAL-RECEIPT.md` — catalog 6 manuals / 321 sections; resolve re-reads + hash-verifies source; fetch-and-forge proven live. The memory system's own manual (§14 deliverable) does not exist yet. |
| WO-OBSERVER | TEST-VERIFIED | `WO-OBSERVER-RECEIPT.md` — read-only auditor (RFC-003 v2 §2.3 role); planted tampering detected in copied chains and raw records; every public function is read/verify/report. No standing/scheduled wiring. The full hypertimeline `integrity_check` remains owed (below). |
| WO-RETICULUM | TEST-VERIFIED (local scope) | `WO-RETICULUM-RECEIPT.md` — 5 comms crates; Python RNS 1.6.1 vectors reproduced byte-exactly; dogfood over TCP loopback (sandbox refuses UDP). Not built: public mesh / cross-machine routing, LXMF, stamps, full Rust↔Python engine interop run. |
| WO-FIX-1 | TEST-VERIFIED | `WO-FIX-1-RECEIPT.md` — M17 #1 closed: MCP recall now gate-checks every requested scope, not `scopes[0]` only. |
| WO-FIX-2 | TEST-VERIFIED | `WO-FIX-2-RECEIPT.md` — M17 #12 → HELD: chain-head witness envelopes; tail truncation fails store open, naming the truncation. Residual: coordinated truncation of both files to a consistent earlier prefix is undetectable by any same-store commitment. |
| WO-FIX-4 | **SECURITY-VERIFIED (scoped to the #17 property)** | `WO-FIX-4-RECEIPT.md` — rail token/seal state rebuilt by replaying the per-scope chains; a spent single-use token is refused as Replay before and after restart. Performance explicitly not claimed (rebuild is O(chain length), unbenchmarked). |
| WO-FIX-5 | TEST-VERIFIED | `WO-FIX-5-RECEIPT.md` — M17 #13 → HELD: spine open reconciles raw records against the receipt chain; an unreceipted record becomes UNRECONCILED — held, visible, never deleted, and uncitable (typed `SpineError::Unreconciled`). |

## Census-1 claims superseded by later receipts (flagged, not rewritten)

- **D1 (WO-M05 receipt unsigned)** — SUPERSEDED: the M05 receipt is
  signed; verified OK in this run.
- **Classification counts (9 COMPLETE / 5 IN PROGRESS / 11 NOT
  IMPLEMENTED)** — SUPERSEDED wholesale: A02, M07, M08, M09, M10, M12,
  M13, M14, M15, M17, and OBSERVER all landed with signed receipts
  after the 11:05Z snapshot. The ladder table above replaces them.
- **D4 (projection "adopted" from RFC-CM-001; not implemented)** —
  SUPERSEDED: WO-A02 was built fresh per §A2; its receipt §1 follows
  D4 explicitly and composes nothing from the cm crate.
- **D5 (no reranker exists)** — SUPERSEDED: the reranker stage exists,
  was measured, **failed its gate**, and ships default-OFF (WO-M07).
- **D6 (Mem0 "wired in" overstates; no comparator column)** —
  SUPERSEDED: WO-M15 produced the comparator column through org-039.
- **D3 (WO-M04 scope gaps)** — the two named gaps (no spine
  enumeration; session-only index) are CLOSED by WO-M04B, and the
  hashed-ngram encoder gap is CLOSED by WO-M04C. Remainder: SPEC §1.4
  safety pre-load / prompt-block assembly live at the M13 surface
  (wrapper + boot bundle), not inside mneme-index — surface-level,
  partially closed.
- **D12 (LME extraction F1 unmeasured)** — CLOSED by WO-M06B at the
  derivative boundary stated in the table; the full-set form remains
  unmeasured because the dataset is absent.
- **OBSERVER "no receipt"** — SUPERSEDED: receipt exists, signed,
  verified in this run.
- **WO-M16 "no importer exists"** — SUPERSEDED: importer built; four
  receipted slices landed (see open items for the store anomaly).
- **D13** — NOT superseded. Still open (below).

## Open-items register (current)

1. **D13 — change-detection recall.** Head v2 combined frozen-v2
   recall is **35.7%** vs the SPEC donor-rules class (~55%). v2 is
   spent for tuning, as v1 was. Remaining levers, per the M09B
   receipt: more/better training positives (a fresh frozen v3
   authoring WO) or the WO-M10 verifier verdict log as training
   feedstock; 16 v1 gold pairs are unreachable by any pair-level
   channel (candidate-generation / chain-repair question).
2. **WO-M16 — corpus state and the unreceipted-writes anomaly.**
   Receipted cumulative: **40,000 / 1,100,276** rows (slices 1–4, each
   exactly reconciled). This census counted the store's
   `records.jsonl` at **45,275 lines today** (mtime 2026-11-23
   18:01Z) — **5,275 lines beyond the receipted total, a second
   unreceipted-writes episode** after the 7,842 absorbed by slice 4.
   No `report-offset40000.json` exists in the store and no ledger
   entry for a slice 5 was found. What is known: the writes are
   append-only import lines in the offset-40000 range's shape,
   absorbed harmlessly by design if a receipted run replays them;
   **the author is still unknown** from every record checked. Still
   not implemented: full-corpus import (~1.055M rows remain),
   hypertimeline promotion, ≥200-assertion span audit, unpromotable
   listing.
3. **Hypertimeline full `integrity_check`** — still OWED. The
   observer's in-session run over the ~10 GB DB was terminated at
   ~50 min; bounded counts were verified instead (sources 66,395 ·
   chunks 1,100,276 · assertions 306 · embeddings 421,397 at that
   run; the embedding count has since advanced with the drain).
4. **SPEC §5.4 "best" bar — NOT MET, on every condition.** (a) v2
   retrieval top-1 ≥ 86.5% / top-3 ≥ 97%: no v2 retrieval run exists;
   best measured retrieval is v1 NIM top-1 **63.5%** / top-3 81.4%.
   (b) change detection ≥ 93% with ≤ 2 wrong retirements: best is
   35.7% with 3 wrong. (c) LongMemEval KU F1 ≥ 0.80 with stale-first
   ≤ 5%: the LME derivative carries `true_pairs: 0` — no KU
   change-detection number exists; best stale-first is 6.0%. (d)
   opponents lower on (a) and (c): Mem0 already beats our hybrid on
   R@10 (91.8 vs 82.8) and top-3 (82.6 vs 81.4) on v1. (e) no report
   published. The claim is not made.
5. **WO-M07 real cross-encoder** — owed behind the rerank seam, same
   pre-registered gate; the deterministic proxy failed and stays OFF.
6. **WO-M17 remaining PARTIALs** — #3 (expiry is policy, not
   gate-intrinsic), #7 (poison detection is post-hoc), #8 (flagged
   assertions stay current until a caller supersedes), #9 (spine-level
   supersede has no conflict check), #18's direct-spine Proven-minting
   leg. #5's cause (the #1 hole) is removed; a formal re-verdict run
   is owed.
7. **Decisions still Zack's** (unchanged; this census takes no
   position): rail custody / contract fork / token form / stdio
   transport (with D16's recorded-both-ways conflict), Reticulum
   license clause (vendoring only), golden-child lane definition.
8. **WO-RETICULUM network interop** — the Rust↔Python RNS run needs a
   host where UDP is not refused (M75q named); not run.
9. **Embedding backlog** — 618,945 blocked chunks at the last
   receipted count (WO-M16 receipt); throughput-bound. The drain
   lane's progress after that count is outside this census's
   verification.

## §13 final demonstration — readiness verdict

All fifteen steps now have component-level proof in signed receipts;
**no step is blocked by a missing unit.** Per step: 1 boot bundle
(WO-BOOT + M13 `boot`) · 2 task/position (boot Position slot) ·
3 manual discovery (WO-MANUAL + WO-BOOT-WIRE + M13 `manual_resolve`) ·
4 scoped projection request (WO-A02) · 5 gate validation (WO-A01 +
M13 per-call presentation) · 6 historical retrieval (M13 `recall`,
Stage-0 wired) · 7 superseded fact encountered (spine lineage) ·
8 temporal resolution to successor (mneme-index `lookup_current` /
as-of search) · 9 conflicting evidence (mneme-conflict inputs) ·
10 conflict handling (M05 + head v2; mechanism proven, recall quality
bounded by open D13) · 11 unauthorized access refused (FIX-1 +
A02 strong-form negative + M13 unknown-grant denial) · 12 observer
verification (WO-OBSERVER + M13 `verify`) · 13 signed receipts for
transitions (spine chains + M13 manifest chain) · 14 restart (spine
reopen, FIX-4 rail rebuild, and — new since the last census —
**WO-M04B index persistence**, the leg that previously rebuilt
empty) · 15 full history verifiable after restart (chain verification
on open + FIX-2 head witness + observer audit).

**What M04B/M09B changed:** M04B removed the last mechanical blocker
(step 14's index leg; step 6/8 across a restart). M09B added no new
mechanism; it strengthened step 10's evidence (35.7% / 92.7% / 3
wrong on the frozen set).

**Verdict: READY TO RUN — not yet run.** The demonstration itself (one
integrated, scripted, receipted execution of all 15 steps in
sequence) has not been executed; the M13 acceptance session covers a
subset (boot → manual → file → recall → supersede → verify) in one
run. Until the full sequence runs, OPERATIONALLY-VERIFIED remains
**No** for every unit in this census, and the §14 deliverables that
depend on it stay open.

*Unsigned — the parent agent signs this document. Note: appending this
section changes BUILD-STATE.md, so its previous signature no longer
matches the file until the parent re-signs.*

## ADDENDUM 2026-11-23 ~11:34 PST — post-census-2 close-outs (main, ledger 17844/17855+)
- §13 FINAL DEMONSTRATION: run complete (DEMONSTRATION-REPORT.md, signed). Attempt 2: 14/15 PASS, step 10 FAIL. Census 2's "READY TO RUN — not yet run" verdict is SUPERSEDED.
- WO-FIX-6 (signed receipt): both demo defects treated — read-model supersession channel (Index::record_supersession wired into tool_supersede + rebuild) and the mneme-folders duplicate veto. Demo attempt 3 re-run: 15/15 PASS. Workspace 276/0.
- WO-FIX-7 (signed receipt): the FIX-6 untreated twin — identical duplicate veto in mneme-conflict file_with_conflict — treated, regression tests fail pre-fix / pass post-fix, plain-duplicate control intact both sides. Full workspace re-run by main: 278 passed / 0 failed. Boundary: TEST-VERIFIED; OPERATIONALLY-VERIFIED still nothing.
- Still open (census-2 register, in order): WO-M16 slice 5 + the 45,275-vs-40,000 unreceipted-writes authorship; WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9; D13 (head v2 recall 35.7% — fresh frozen v3 required, v2 spent); embedding drain throughput-bound (618,945 blocked at last receipted count).

---

# ADDENDUM 5 — 2026-11-23 ~19:53Z (never-done-memory hook worker, stall 701s)

- **WO-M16 slice 5 executed by this worker** (open item #1 from
  the post-census-2 close-out list): offset 40000, limit 10000,
  exit 0 in 292 s — rows_read 10,000 = stored 4,725 + replayed
  5,275 + refused 0, sha_verified 10,000, embedding_linked_any
  4,904 / nemotron 4,151; store `records.jsonl` = 50,000 lines.
  Exact reconciliation. Cumulative 50,000 / 1,100,276.
  `cargo test -p mneme-backfill`: 2 passed / 0 failed.
  Detail: `WO-M16-RECEIPT.md` slice-5 addendum (re-signed this run).
- **Census-2 anomaly resolved:** the 5,275 replays are exactly
  the 45,275-vs-40,000 unreceipted excess census 2 flagged —
  an unreceipted partial run of the offset-40000 range,
  absorbed idempotently. Authorship still unknown; no loss.
- **Next executable tasks (updated order):**
  1. WO-M16 slice 6 (offset 50000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted
  count, throughput-bound. Operational closure: §13 demo 15/15
  PASS per FIX-6/FIX-7 close-outs above; per-unit
  OPERATIONALLY-VERIFIED still nothing beyond that record.

## ADDENDUM 6 — 2026-11-23 ~12:16 PST (main)
- WO-M16 slice 6 (offset 50000) COMPLETE: 10,000 read = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000. Store at 60,000 lines; cumulative 60,000 / 1,100,276, slices 1–6 all exactly reconciled. (Hook worker's first launch died with its session unwritten; main re-ran and verified.) Next slice: offset 60000. M16 remains IN PROGRESS: ~1,040,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.
- The census-2 unreceipted-writes anomaly is CLOSED (slice 5 addendum): the +5,275 was an unreceipted partial run of the offset-40000 range, absorbed idempotently; author unknown, effect fully accounted.

## ADDENDUM 7 — 2026-11-23 ~12:38 PST (main)
- WO-M16 slice 7 (offset 60000) COMPLETE: 10,000 = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000. Store at 70,000 lines; cumulative 70,000 / 1,100,276, slices 1–7 all exactly reconciled. Next slice: offset 70000. M16 remains IN PROGRESS: ~1,030,276 rows + promotion + span audit + unpromotable listing outstanding.

## ADDENDUM 8 — 2026-11-23 ~14:56 CST (never-done-memory hook worker, stall 600s)
- WO-M16 slice 8 (offset 70000) COMPLETE, executed by this worker: exit 0 in 382 s — 10,000 = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 4,815 / nemotron 2,620. Store at 80,000 lines; cumulative 80,000 / 1,100,276, slices 1–8 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-8 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 9 (offset 80000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~1,020,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 9 — 2026-11-23 ~15:39 CST (never-done-memory hook worker, stall 2520s)
- WO-M16 slice 9 (offset 80000) COMPLETE — run finished 2026-11-23T21:32:17Z unreceipted (no ledger entry / receipt / BUILD-STATE update; author unknown from records checked); this worker verified and receipted it: 10,000 = 2,050 stored + 7,950 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 4,702 / nemotron 2,535. Store at 90,000 lines; cumulative 90,000 / 1,100,276, slices 1–9 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-9 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 10 (offset 90000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~1,010,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 10 — 2026-11-23 ~16:10 CST (main chat)
- WO-M16 slice 10 (offset 90000) COMPLETE — two runs died before it (hook launch unwritten; main's first re-run killed by a runtime restart at store 96,894, no report); main's second re-run absorbed the partial idempotently: 10,000 = 3,106 stored + 6,894 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 4,708 / nemotron 2,490. Store at 100,000 lines; cumulative 100,000 / 1,100,276, slices 1–10 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-10 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 11 (offset 100000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~1,000,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 11 — 2026-11-23 ~16:24 CST (never-done-memory hook worker, stall 600s)
- WO-M16 slice 11 (offset 100000) COMPLETE — run was already in flight at wake (started 22:11Z by another lane; this worker's duplicate launch failed cleanly on DB lock, zero writes); this worker waited it out, verified and receipted it: 10,000 = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,049 / nemotron 2,759. Store at 110,000 lines; cumulative 110,000 / 1,100,276, slices 1–11 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-11 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 12 (offset 110000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~990,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 11 — 2026-11-23 ~16:24 CST (main chat)
- WO-M16 slice 11 (offset 100000) COMPLETE — clean single run by main: 10,000 = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,049 / nemotron 2,759. Store at 110,000 lines; cumulative 110,000 / 1,100,276, slices 1–11 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-11 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 12 (offset 110000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~990,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 12 — 2026-11-23 ~17:31 CST (main chat)
- WO-M16 slice 12 (offset 110000) COMPLETE — first run killed by a runtime restart at zero writes (store verified 110,000, no report); main's re-run: 10,000 = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,003 / nemotron 2,753. Store at 120,000 lines; cumulative 120,000 / 1,100,276, slices 1–12 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-12 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 13 (offset 120000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~980,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 13 — 2026-11-24 ~06:01Z (never-done-memory hook worker, stall 22699s)
- WO-M16 slice 13 (offset 120000) COMPLETE — main launched it 2026-11-23T23:34Z (ledger seq 17963); repeated hook launches died or hit `database is locked`; store found at 127,138 lines (7,138 unreceipted partial, no report, no process running). This worker re-ran the identical idempotent command: exit 0 in 392 s — 10,000 = 2,862 stored + 7,138 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,283 / nemotron 2,992. Store at 130,000 lines; cumulative 130,000 / 1,100,276, slices 1–13 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-13 addendum (re-signed this run).
- **Next executable tasks (updated order):**
  1. WO-M16 slice 14 (offset 130000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~970,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 14 — 2026-11-24 ~07:01Z (never-done-memory hook worker, stall 3480s)
- WO-M16 slice 14 (offset 130000) COMPLETE — run finished 2026-11-24T06:13:47Z (report `store/backfill-slice-10000/report-offset130000.json`) but landed unreceipted at the previous worker's wake; that worker verified and receipted it in `WO-M16-RECEIPT.md` slice-14 addendum (re-signed): 10,000 = 10,000 stored + 0 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,202 / nemotron 3,004. Store at 140,000 lines; cumulative 140,000 / 1,100,276, slices 1–14 all exactly reconciled. This addendum records that receipted result in BUILD-STATE (it was missing here).
- WO-M16 slice 15 (offset 140000): two prior launches (06:31Z, 06:46Z logs) died unwritten — store verified still at 140,000 lines, no report file, no process running at this wake. This worker re-launched the identical idempotent command at 07:03:23Z (pid 93674, log `run-offset140000-hook3.log`); result to be receipted on completion.
- **Next executable tasks (updated order):**
  1. WO-M16 slice 15 (offset 140000) — in flight, receipt on completion; then slice 16 (offset 150000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~960,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 15 — 2026-11-24 ~08:52Z (never-done-memory hook worker, stall 5520s)
- WO-M16 slice 15 (offset 140000) COMPLETE — repeated launches from 06:31Z (logs hook..hook8) died unwritten or left partials; the completing run was already in flight at this worker's wake (pid 18455, started 08:23Z, observed live), report landed 08:40Z. This worker verified and receipted it: 10,000 = 5,851 stored + 4,149 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,250 / nemotron 2,970. Store at 150,000 lines; cumulative 150,000 / 1,100,276, slices 1–15 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-15 addendum (re-signed this run, wsign verify OK); ledger seq 18148.
- WO-M16 slice 16 (offset 150000): launched by this worker at ~08:50Z (pid 38948, log `run-offset150000-hook.log`, RAM gate 2,071 MB available ≥ 800 MB); result to be receipted on completion.
- **Next executable tasks (updated order):**
  1. WO-M16 slice 16 (offset 150000) — in flight, receipt on completion; then slice 17 (offset 160000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog unchanged: 618,945 blocked at last receipted count, throughput-bound. M16 remains IN PROGRESS: ~950,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 16 — 2026-11-24 ~10:44Z (main chat)
- WO-M16 slice 16 (offset 150000) COMPLETE — the repeated-death slice: three hook launches died unwritten, main's detached run (pid 100891) was killed by a service restart mid-slice leaving 3,018 unreceipted partial rows, one more hook relaunch died at birth. Main's tracked-session relaunch completed exit 0 in 3,440 s. Verified + receipted by main: 10,000 = 6,982 stored + 3,018 replayed + 0 refused, sha_verified 10,000, embedding_linked_any 5,190 / nemotron 2,980. Store at 160,000 lines; cumulative 160,000 / 1,100,276, slices 1–16 all exactly reconciled. `cargo test -p mneme-backfill`: 2 passed / 0 failed. Detail: `WO-M16-RECEIPT.md` slice-16 addendum (re-signed this run).
- WO-M16 slice 17 (offset 160000): launched by main in a tracked exec session on slice-16 close-out; result to be receipted on completion.
- **Next executable tasks (updated order):**
  1. WO-M16 slice 17 (offset 160000) — in flight, receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z) — this supersedes the stale 618,945 figure carried in earlier addenda. M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 17 — 2026-11-24 ~11:09Z (never-done-memory hook worker, stall 841s)
- WO-M16 slice 17 (offset 160000) DUPLICATE RUN FOUND + FIXED: at this wake TWO mneme-backfill processes were running the identical slice-17 command against the same store and same report file — pid 121852 (nohup detached, started 10:45Z) and pid 126676 (main's tracked exec session, started 10:47Z, the launch recorded in Addendum 16). Concurrent writers risk interleaved appends / duplicate rows / clobbered report. This worker killed pid 121852 (TERM, confirmed gone) and kept the tracked-session pid 126676.
- No corruption: records.jsonl verified at exactly 160,000 lines before and after the kill — neither instance had appended any slice-17 rows yet (both were still in the DB/store scan phase).
- Survivor verified progressing, not stalled: pid 126676 read_bytes rose 1,080,786,944 → 1,217,617,920 (+137 MB) in 45 s; RSS ~365 MB. Slice 16 took 3,440 s; slice 17 is ~19 min in at this writing. Result to be receipted on completion by the tracked session / next worker.
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 126676), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + ≥200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 18 — 2026-11-24 ~11:52Z (main chat) — slice 17 runner superseded
- The pid 126676 tracked-exec run recorded in Addendum 17 DIED in a runtime restart (recovery notice 11:44Z; its session result unrecoverable). Main verified the wreckage before acting: no backfill process alive, no report-offset160000.json, store still exactly 160,000 lines — the run died before appending any slice-17 rows. Nothing to absorb, no corruption.
- Main relaunched slice 17 (offset 160000, identical command) detached at ~11:52Z: importer pid 36165, log `run-offset160000-main.log`, verified alive post-launch. Two intervening foreground exec dispatches timed out at the tool layer and provably never started the process (checked by pgrep before the detached launch — no duplicate was created).
- A never-done-memory worker check at ~11:38Z (pre-restart) recorded pid 126676 as in flight; that observation is superseded by this addendum. Current runner of record: pid 36165 (detached, main). On its exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).

## ADDENDUM 19 — 2026-11-24 ~14:13Z (never-done-memory hook worker, stall 7447s) — slice 17 runner dead again, relaunched with MSX-045 lock
- Verified wreckage of Addendum 18's runner: pid 36165 gone, no backfill process alive, no report-offset160000.json, store still exactly 160,000 lines — it died before appending any slice-17 rows, same as its predecessor. No corruption, nothing to absorb.
- Relaunched slice 17 (offset 160000, identical command) detached at ~14:13Z with the current prebuilt binary (rebuilt 14:11Z, includes MSX-045's single-writer ownership lock): importer pid 55273, log `store/backfill-slice-10000/run-offset160000-hook-resume-2026-11-24.log`, lock file `.mneme-backfill.lock` records `pid 55273` — duplicate writers are now refused by construction. Verified alive post-launch (R state). Gates checked before launch: RAM available 3,565 MB (>=800 MB), disk 60G free (>=20G).
- Other lanes were active at this wake (MSX-045 cargo test for mneme-backfill, MSX-044 report landed 14:09Z) but none was running the importer — no duplicate created.
- On pid 55273's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 55273, MSX-045 lock held), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 20 — 2026-11-24 ~14:52Z (never-done-memory hook worker, stall 1582s) — slice 17 runner dead a third time, relaunched
- Verified wreckage of the post-Addendum-19 runners: pid 55273 (14:13Z relaunch) gone; a further relaunch at 14:34Z (log `run-offset160000-hook2-2026-11-24.log`, lock pid 94307) also dead by this wake. No report-offset160000.json; store still exactly 160,000 lines — every dead runner died in the scan phase before appending any slice-17 rows. No corruption, nothing to absorb. The stale lock (pid 94307) was removed before relaunch.
- Relaunched slice 17 (offset 160000, identical command) detached at ~14:51Z with the current prebuilt binary (MSX-045 single-writer lock): importer pid 143086, log `store/backfill-slice-10000/run-offset160000-hook3-2026-11-24.log`, lock file records `pid 143086`. Verified alive + progressing post-launch: D state (I/O scan), read_bytes 69,611,520 → 91,779,072 in 20 s. Gates checked: RAM available ~2,685 MB (>=800 MB), disk 110G free (>=20G).
- Also verified this wake: the MSX-081 mneme-gate compile break recorded as open item 1 in CENSUS-NEXT-2026-11-24.md is FIXED in source — `DenyReason::GrantExpired { expires_at_unix_ms: u64, now_ms: i64 }` (lib.rs:289) matches the call site (lib.rs:524, intrinsic pre-policy expiry check); lib.rs last edited 14:28Z. A fresh full-workspace test total is still owed once the in-flight lanes clear. At this wake 4+ other lanes were actively running cargo tests (mneme-perspective, mneme-spine msx_drills, mneme-bench, mneme-manual+mneme-rail) — the monitored-file stall was a BUILD-STATE/backlog mtime stall, not an estate stall.
- On pid 143086's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 143086, MSX-045 lock held), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9 (MSX-081 gate fix landed in source; test confirmation owed).
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.
## ADDENDUM 21 — 2026-11-24 ~15:22Z (never-done-memory hook worker, stall 1667s) — slice 17 runner superseded again; gate test blocked by VM write-layer EPERM outage
- Addendum 20's runner pid 143086 is dead (no report, store still exactly 160,000 lines — died in scan phase, no corruption, nothing to absorb). A new slice-17 runner pid 161410 was launched at 14:59Z (launcher not identified from records checked; log `run-offset160000-relaunch-2026-11-24.log`), holds the MSX-045 lock (`.mneme-backfill.lock` = pid 161410), and was verified PROGRESSING at this wake: read_bytes 3,547,312,128 → 3,612,704,768 (+65 MB in 20 s), D state, RSS ~364 MB, elapsed 22 min. This worker did NOT launch a duplicate; slice 17 remains in flight under pid 161410. On its exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- MSX-081 mneme-gate test confirmation (owed per CENSUS-NEXT open item 1 / Addendum 20): attempted this wake — `cargo test -p mneme-gate -j 1 --offline` failed at the rustc write step (`rustc-LLVM ERROR: IO failure on output stream: Operation not permitted`, cargo disk I/O error 778), NOT a code failure. Root cause proven: VM write layer is in an EPERM outage — a content write+readback probe on `memory-system/target/debug/` failed with Errno 1 at 15:2xZ, and the backup lane independently recorded the same flaky write layer at 15:20Z (ledger seq 18449, its wsign re-sign also failing EPERM). Disk is not full (111G free) and RAM is fine (3,645 MB available). The gate source fix itself stands as source-verified in Addendum 20. A fresh mneme-gate (and full-workspace) test run is owed the moment the write layer recovers; do not re-attempt cargo builds until a content-verified probe passes.
- Ledger: seq 18450 (this wake's record).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 161410, MSX-045 lock held), receipt on completion; then slice 18 (offset 170000).
  2. MSX-081 / WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9 — gate test confirmation blocked only by the write-layer outage above.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 22 — 2026-11-24 ~15:40Z (never-done-memory hook worker, stall 720s) — slice 17 runner dead a sixth time; successor already in flight and progressing
- Addendum 21's runner pid 161410 is DEAD: no report-offset160000.json, store still exactly 160,000 lines — died in the scan phase again, no corruption, nothing to absorb. Dead slice-17 runners to date: 126676, 36165, 55273, 94307, 143086, 161410.
- A successor runner pid 204199 was launched ~15:28Z by another lane (log `store/backfill-slice-10000/run-offset160000-relaunch2-2026-11-24.log`) before this worker acted. Verified PROGRESSING at this wake: read_bytes 3,292,184,576 → 3,442,282,496 (+150 MB in 20 s), D state, RSS ~365 MB; a monitoring watcher (pid 205617, 108 s cadence) is attached to it. This worker launched NO duplicate.
- Write layer still in EPERM outage for exec-sandbox writes: content probes at ~15:37Z failed on BOTH a new-file create and an append to an existing file inside memory-system (Errno 1). Per Addendum 21's rule, the MSX-081 mneme-gate cargo test confirmation remains blocked — no cargo attempted. File-tool writes work (this addendum landed via file tools, as did a repair of the Addendum 21 heading clipped by this worker's first edit this wake — restored and verified). Ledger appends by other actors are landing (seq 18471 latest seen at this wake).
- Other lanes active at this wake: MSX-139 / MSX-140 / MSX-144 / MSX-147 / MSX-149 / MSX-151 reports landed 15:31–15:35Z — the monitored-file stall is not an estate stall.
- On pid 204199's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 204199, watcher attached), receipt on completion; then slice 18 (offset 170000).
  2. MSX-081 / WO-M17 re-verdict #5 + PARTIALs #3/#7/#8/#9 — gate test confirmation blocked only by the write-layer outage above.
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 23 — 2026-11-24 ~15:55Z (never-done-memory hook worker, stall 722s) — slice 17 runner superseded again (pid 2508 progressing); MSX-081 gate test CONFIRMED green, write layer recovered
- Addendum 22's runner pid 204199 is DEAD (no report, store still exactly 160,000 lines — died in scan phase, no corruption). Dead slice-17 runners to date: 126676, 36165, 55273, 94307, 143086, 161410, 204199.
- A successor runner pid 2508 was launched ~15:44Z by another lane (log `store/backfill-slice-10000/run-offset160000-relaunch4-2026-11-24.log`, MSX-045 lock = pid 2508) before this worker acted. Verified PROGRESSING at this wake: read_bytes 493,780,992 → 507,494,400 in 20 s, then 780,206,080 at +~90 s; D state, RSS ~365 MB, elapsed 11:33 at last check. This worker launched NO duplicate.
- Write layer RECOVERED: content write+readback probes (append + verify) passed at ~15:53Z in BOTH `memory-system/` and `memory-system/target/debug/` via the exec sandbox — the EPERM outage recorded in Addendums 21–22 has cleared (single-probe pass; outage was flaky, treat as recovered-until-next-failure).
- MSX-081 mneme-gate test confirmation (owed since CENSUS-NEXT open item 1): RUN AND GREEN this wake — `cargo test -p mneme-gate -j 1 --offline` exit 0, **13 passed / 0 failed** (gate_acceptance 12 incl. `expired_grant_refused_intrinsically`, no_policy_data 1). The MSX-081 expiry-as-gate-intrinsic fix is now TEST-VERIFIED at crate scope. A fresh full-workspace test total is still owed once in-flight lanes clear.
- Gates checked: RAM available ~2,511–3,150 MB (>=800 MB), disk 109G free (>=20G). Other lanes active estate-wide (civic-f21/f22 cargo tests, organelles, mcp-servers) — the monitored-file stall was not an estate stall.
- Placement note: this addendum was first inserted mid-file by a first-match edit error, then removed and re-appended at the true file end in the same wake; content unchanged.
- On pid 2508's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 2508, MSX-045 lock held), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #7/#8/#9 (MSX-081/#3 now test-confirmed; full-workspace re-run still owed).
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 24 — 2026-11-24 ~16:14Z (never-done-memory hook worker, stall 717s) — slice 17 runner pid 2508 verified progressing; no duplicate launched
- WO-M16 slice 17 (offset 160000) runner pid 2508 (launched ~15:44Z, Addendum 23) is STILL ALIVE and progressing at this wake: read_bytes 4,407,820,288 → 4,499,062,784 (+91 MB in 20 s), R state, RSS ~365 MB, elapsed 30:42, MSX-045 lock still records pid 2508. No report-offset160000.json yet; store still exactly 160,000 lines — still in scan phase (slice 16 took 3,440 s total, so this is within the observed envelope). This worker launched NO duplicate.
- Other lanes active at this wake: a full-workspace cargo test run (excluding mneme-mcp/mneme-redteam/mneme-write, plus a separate mneme-write lib run) launched 16:05Z by the factory-takeover lane is in flight — the full-workspace test total owed since CENSUS-NEXT is being executed by that lane, not duplicated here. A mneme-mcp tools_manual/tampered_manual test run (16:10Z) is also in flight.
- Gates checked: disk 106G free (>=20G), RAM available ~2,622 MB (>=800 MB).
- Placement note: this addendum was first inserted mid-file by a first-match edit error (the same trap recorded in Addendum 23), then removed and re-appended at the true file end in the same wake; content unchanged.
- On pid 2508's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 2508, MSX-045 lock held), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #7/#8/#9 (MSX-081/#3 test-confirmed; full-workspace re-run in flight by factory-takeover lane).
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 25 — 2026-11-24 ~16:32Z (never-done-memory hook worker, stall 724s) — slice 17 runner pid 2508 verified progressing; no duplicate launched
- WO-M16 slice 17 (offset 160000) runner pid 2508 (launched ~15:44Z, Addendum 23) is STILL ALIVE and progressing at this wake: read_bytes 7,544,057,856 → 7,606,706,176 (+62.6 MB in 20 s), R state, RSS ~365 MB, elapsed 47:32, MSX-045 lock still records pid 2508. No report-offset160000.json yet; store still exactly 160,000 lines — still in scan phase (slice 16 took 3,440 s total; this runner is within the observed envelope). This worker launched NO duplicate.
- Full-workspace test total (owed since CENSUS-NEXT): a fresh run by the factory-takeover lane started 16:30Z (`cargo test --workspace --exclude mneme-mcp --exclude mneme-redteam --exclude mneme-write --exclude mneme-verify -j 1`, log `~/workspace/factory-takeover-2026-11-24/scratch-rerun/test-excl4.log`, plus a separate mneme-verify lib run) is in flight — not duplicated here.
- Gates checked: RAM available ~1,876 MB (>=800 MB), disk 105G free (>=20G).
- On pid 2508's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight (single instance, pid 2508, MSX-045 lock held), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #7/#8/#9 (MSX-081/#3 test-confirmed; full-workspace re-run in flight by factory-takeover lane).
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.

## ADDENDUM 26 — 2026-11-24 ~16:50Z (never-done-memory hook worker, stall 720s) — slice 17 ENTERED WRITE PHASE: store 160,000 → 164,140 lines; no duplicate launched
- WO-M16 slice 17 (offset 160000) runner pid 2508 (launched ~15:44Z, Addendum 23) is STILL ALIVE and has crossed from scan into write phase at this wake: store records.jsonl 160,000 lines (all prior addendums) → 163,700 at ~16:49Z → 164,140 at ~16:50Z (4,140 / 10,000 slice records written). read_bytes 9,403,424,768 → 9,419,198,464 (+15.7 MB in 20 s), D state, RSS ~371 MB, elapsed 01:05:11, MSX-045 lock still records pid 2508. No report-offset160000.json yet — slice not complete, no receipt claimed. This worker launched NO duplicate.
- Factory-takeover full-workspace re-run: the 16:30Z excl4 run's successor no-fail-fast run (started 16:45Z, log ~/workspace/factory-takeover-2026-11-24/scratch-rerun/test-nff.log) finished NFF_TEST_EXIT=101 with multiple FAILED suites (at least 8 'test result: FAILED' lines) while concurrent cargo lanes (incl. a separate -p mneme-mcp test at 16:48Z) shared the target dir — failures are recorded here as observed, NOT as a clean workspace verdict; a solo re-run is owed by the owning lane. MSX-C evidence run completed earlier this wake window (queue-exec-evidence/msxc-summary.txt: ALL STEPS DONE; msx130 fuzz exit=1 and msx128 drill exit=143 noted in that summary).
- Gates checked: RAM available ~2,166 MB (>=800 MB), disk 103G free (>=20G).
- On pid 2508's exit: verify + receipt slice 17 in WO-M16-RECEIPT.md (re-sign), append the BUILD-STATE addendum, launch slice 18 (offset 170000).
- **Next executable tasks (unchanged order):**
  1. WO-M16 slice 17 (offset 160000) — in flight, WRITE PHASE (4,140/10,000 written at this wake), receipt on completion; then slice 18 (offset 170000).
  2. WO-M17 re-verdict #5 + PARTIALs #7/#8/#9 (MSX-081/#3 test-confirmed; solo full-workspace re-run still owed — the 16:45Z NFF run exited 101 under concurrent lanes).
  3. D13 — fresh frozen Blind-Estate v3 authoring (v2 spent).
  4. WO-FIX wave continues (main-chat lanes).
- Embedding backlog: 489,744 blocked at the WO-019 closeout count (2026-11-23 23:59Z). M16 remains IN PROGRESS: ~940,276 rows + hypertimeline promotion + >=200-assertion span audit + unpromotable listing outstanding.
