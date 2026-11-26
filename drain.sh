#!/usr/bin/env bash
# WO-M16 unattended drain supervisor.
# Deterministic program: batching, retries, checkpointing (report files are
# the checkpoints), lock recovery, and progress counters all live here.
# Zero LLM involvement. State is derived from the slice report files and the
# store itself, so killing and relaunching this script at any point resumes
# exactly where the migration actually is.
set -u
MS="$HOME/workspace/memory-system"
STORE="$MS/store/backfill-slice-10000"
DB="$HOME/workspace/drive-archive-embed/work/state-2026-11-18.sqlite"
BIN="$MS/target/debug/mneme-backfill"
LOG="$STORE/drain.log"
TOTAL=1100276
LIMIT=10000
export TMPDIR="$MS/.tmp"

log() { echo "$(date -u +%FT%TZ) $*" >> "$LOG"; }

store_count() { wc -l < "$STORE/records.jsonl"; }

next_offset() {
  local b=0
  while [ -f "$STORE/report-offset$b.json" ]; do b=$((b + LIMIT)); done
  echo "$b"
}

# Archive a lock whose pid is dead (the established orphan procedure,
# automated). A lock held by a live process is never touched.
clear_dead_lock() {
  local lock="$STORE/.mneme-backfill.lock"
  [ -f "$lock" ] || return 0
  local pid
  pid=$(grep -oE '[0-9]+' "$lock" | head -1)
  if [ -n "$pid" ] && [ -d "/proc/$pid" ]; then
    return 1 # held by a live process
  fi
  mv "$lock" "$STORE/.mneme-backfill.lock.orphaned-$(date -u +%Y%m%dT%H%M%SZ)"
  log "archived orphan lock (pid=${pid:-none})"
  return 0
}

log "drain supervisor start pid=$$ store=$(store_count) target=$TOTAL"
fail_offset=-1
fail_count=0
drain_start=$(date +%s)

while true; do
  off=$(next_offset)
  if [ "$off" -ge "$TOTAL" ]; then
    count=$(store_count)
    elapsed=$(( $(date +%s) - drain_start ))
    if [ "$count" -eq "$TOTAL" ]; then
      log "DRAIN-COMPLETE store=$count target=$TOTAL supervisor_elapsed=${elapsed}s"
    else
      log "DRAIN-DISCREPANCY store=$count target=$TOTAL — all reports present but counts disagree"
    fi
    break
  fi

  avail=$(free -m | awk '/^Mem:/{print $7}')
  if [ "$avail" -lt 800 ]; then sleep 60; continue; fi

  if pgrep -f "memory-system/target/debug/mneme-backfill" > /dev/null; then
    sleep 30; continue # a slice is already running (e.g. launched before this supervisor); wait it out
  fi

  clear_dead_lock || { sleep 30; continue; }

  expected=$LIMIT
  if [ $((off + LIMIT)) -gt "$TOTAL" ]; then expected=$((TOTAL - off)); fi

  start=$(date +%s)
  "$BIN" --db "$DB" --store "$STORE" --limit "$LIMIT" --offset "$off" \
    --report "$STORE/report-offset$off.json" >> "$STORE/run-drain-offset$off.log" 2>&1
  rc=$?
  elapsed=$(( $(date +%s) - start ))

  if [ $rc -ne 0 ] || [ ! -f "$STORE/report-offset$off.json" ]; then
    if [ "$off" -eq "$fail_offset" ]; then fail_count=$((fail_count + 1)); else fail_offset=$off; fail_count=1; fi
    log "SLICE-FAIL offset=$off rc=$rc elapsed=${elapsed}s consecutive_failures=$fail_count"
    if [ "$fail_count" -ge 5 ]; then
      log "DRAIN-BLOCKED offset=$off — 5 consecutive failures, failing closed"
      break
    fi
    sleep 60; continue
  fi
  fail_offset=-1; fail_count=0

  read -r stored replayed refused sha lk_any nemo <<< "$(python3 - "$STORE/report-offset$off.json" <<'PY'
import json, sys
r = json.load(open(sys.argv[1]))
print(r.get("stored", -1), r.get("replayed", -1), r.get("refused", -1),
      r.get("sha_verified", -1), r.get("embedding_linked_any", -1),
      r.get("embedding_linked_nemotron", -1))
PY
)"
  got=$((stored + replayed + refused))
  count=$(store_count)
  if [ "$got" -ne "$expected" ]; then
    log "SLICE-DISCREPANCY offset=$off stored=$stored replayed=$replayed refused=$refused expected_total=$expected — failing closed"
    break
  fi
  rate=0; [ "$elapsed" -gt 0 ] && rate=$((got / elapsed))
  log "slice offset=$off stored=$stored replayed=$replayed refused=$refused sha_verified=$sha embedding_any=$lk_any nemotron=$nemo elapsed=${elapsed}s rows_per_s=$rate store=$count"
done
log "drain supervisor exit"
