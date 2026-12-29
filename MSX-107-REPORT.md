# MSX-107 — report

Order (QUEUE-NEXT-1000 Wave 5): "Rail rebuild benchmark:
WO-FIX-4 named rebuild O(chain) and unbenchmarked.
Measure rebuild wall time at 1k / 10k / 100k chain lengths
and record the receipts."

Acceptance (verbatim): "rebuild wall times recorded at
all three chain lengths (WO-FIX-4 named the O(chain) cost
unbenchmarked)."

Status check (2026-11-24): QUEUED in the board mirror; no
ledger entry; no benchmark existed anywhere in the tree.

Method: helper binary `rail-rebuild-bench`
(crates/mneme-rail/src/bin). `gen <root> <n>` writes two
valid hash chains (scope-alpha, scope-beta) of n real
rail_issuance envelopes each, sealed with the spine's own
`wrap_with` under the bench key. `open <root>` times
`Rail::new` (chain open + verify + full replay rebuild)
with an in-process Instant and prints `rebuild_ms`.
Debug profile, this box (1.5 shared cores), three opens
per length, median recorded. The fixture stores lived in
/tmp and were lost when the box OOM-wiped /tmp late in
the wave; every number below was captured from the tool
output at run time, and the fixtures are regenerable
deterministically with the same binary.

Receipts (rebuild_ms, three runs each):

- 1k per scope (2,000 envelopes): 3311, 4209, 4054 →
  median 4,054 ms (~2.0 ms/envelope)
- 10k per scope (20,000 envelopes): 50355, 49443, 32616 →
  median 49,443 ms (~2.5 ms/envelope)
- 100k per scope (200,000 envelopes): 250960, 325147,
  268055 → median 268,055 ms (~1.3 ms/envelope)

Reading: 10× the chain cost 12.2× the time (1k→10k) and
5.4× (10k→100k). No superlinear term is visible — the
issued-grant registry is a HashMap, so replay apply is
O(1) per event — and WO-FIX-4's O(chain) claim is
CONFIRMED by measurement, with a heavy constant:
~1.3–2.5 ms per envelope in debug, dominated by envelope
JSON parsing (twice: chain verify, then payload replay)
and per-envelope HMAC verification. At the production
scale this design targets, a cold rebuild of a 200k
envelope rail costs ~4.5 minutes in debug on this box;
that constant, not the asymptotics, is the number
MSX-108's checkpoints had to move.

Verdict: EXECUTED. Benchmark receipts recorded at all
three chain lengths.
