---
name: auto-plan-regress
description: >
  Run a due batch regression on the default-branch checkout as a single instance.
  Use for /auto-plan:regress, a requested batch, or a delivery/milestone due check.
  Records actual results and routes new failures to fix-forward work.
---

# /auto-plan:regress — Verify a delivered batch

Announce the skill. This tier applies where the repository defines a batch
gate. For auto-lang it is the `cargo t all` queue and the applicable UI/Man
owner legs. The scheduler invokes it after a due event or user request.

## Due check

Read `docs/plans/.last-batch-regression.json`, Git history after its
`covered_commit`, and archived delivery records. In auto-lang a batch is
due when an ID divisible by 10 was delivered or a named milestone actually
reached its Roadmap exit conditions in that window. Identify the covering
default-branch commit. Use the commit window to handle out-of-order
deliveries. Recover missing/invalid receipt data from verified historical
batch evidence if possible; otherwise evaluate the current delivery or
milestone. Multiple events in one window share a single pass.

## Run and triage

- Use the default-branch checkout, clean except for permitted shared
  bookkeeping. Check machine-wide build/test occupancy and active worktree
  gates. Run one instance and wait if another heavy gate is active.
- Run the agreed complete group union once. In auto-lang use the currently
  defined fixed groups, read the driver receipts, and record UI/Man legs
  independently under their owners. Preserve original checks, platform
  conditions, exclusions and ignored cases. Record explicit pending and
  NOT_RUN rather than treating selection or partial execution as a pass.
- Compare actual test identities and failure shapes with previous driver
  receipts, archived Plan records and `docs/plans/KNOWN-DEBT-AND-RISKS.md`.
  Distinguish known-reds-only from all-green. Attribute new failures using
  test scope and the merged commit window. Route them to fix-forward owner
  or plan; record deferred debt and keep landed history.

## Receipt

Commit the batch receipt in the configured repository path. For auto-lang
preserve `last_covered_plan_id` (highest delivered ID at run time),
`timestamp`, `covered_commit`, `legs`, `new_reds`, and `known_reds_seen`.
Record triggering Plans/milestones and commits, actual commands, selected
groups, source/dependency/config/input identities, execution receipts,
preparation versus execution time, exclusions, and triage. Selection-only
or incomplete coverage does not advance `covered_commit`. Per-Plan repair
and landing belong to the corresponding stage skills.
