---
name: auto-plan-work
description: >
  Implement or repair an authorized Plan in its dedicated worktree. Use for /auto-plan:work,
  executing a Plan, or resolving a needs_fix handoff. Starts from the Plan and affected code and tests.
---

# /auto-plan:work — Implement and verify

Announce the skill. Read the shared Plan, current revision, open tasks, last
handoff or findings, and repository instructions. Check the affected code
and tests. Follow particular Design/Roadmap links only to resolve a material
gap or suspected conflict. An authorized `drafting` Plan enters `executing`.
Resume an `executing` Plan from task IDs and verified evidence. If another
dispatcher still owns the Plan, reconcile ownership before writing.

## Worktree and ownership

- Use the designated shared Plan file and one implementation worktree per
  repo per Plan. From `git worktree list --porcelain`, verify ownership,
  absolute path, branch, repository and baseline. Reuse the active tree or
  create it per the repository's rules before editing. Assert the actual
  tool working directory and branch. Preserve unexpected user changes and
  reconcile concurrent Plan edits with the single Plan writer.
- In auto-musk use `D:/autostack/.wt/musk-NNN/auto-musk`, branch
  `plan-NNN-dev`. In auto-lang follow its `lang-NNN` group and local
  L0/fix conventions. Use sibling dependency worktrees when changing
  another repo. Dependency discovery uses environment override, then
  the group sibling, then the dependency's main checkout. Never create
  junctions or symlinks in a worktree. Report unrelated main-checkout code WIP
  to its owner. Worktree isolation also applies to incidental and small fixes.
- Work, review and merge use the same authoritative worktree in sequence.
  Commit units of work. Record path/branch, base and current commit,
  dependency identities and approval scope. Freeze implementation writes
  during review. For an authorized incremental landing obtain its commit-bound
  phase review and gate, keep the overall Plan executing, and sync/reverify
  before the next phase. Fold authorized dependency work promptly after
  review and successful consumer integration.
- Keep temporary probes, outputs and logs in the approved scratch scope
  (`D:/autostack/plan-artifacts/plan-<NNN>/` for these repos). Use the
  registry of owned scopes. Keep durable commands, results, case inputs and
  short excerpts in the Plan. Keep scratch outside checkouts, including
  `docs/plans/attachments/` and worktree-local evidence directories.

## Implement from the Plan

1. Take the next dependency-ready task. If the current harness provides a
   native task tracker, register the in-scope Plan IDs, update their state
   and restore task state from the verified Plan on resume. The Plan owns
   progress across sessions.
2. Implement the agreed behavior. For high-risk work or repairs, confirm the
   actual entrypoint, invariant, relevant producers/consumers or states,
   and an assertion that distinguishes the failure. Apply the
   [verification contract](../auto-plan-new/references/verification-contract.md)
   when relevant. For a finding, retain the reproducible case and accepted
   control, check affected sibling paths and close the common cause. Bind any
   permanent test to the actual entrypoint and assertion.
3. Run the planned or justified equivalent tests for the affected scope.
   Record command, actual result and its source/dependency/config/input
   identity, and distinguish passed, failed, skipped, and unexecuted work.
   Reuse evidence for unchanged inputs. One passing aggregate does not
   establish a specific required observable.
4. Mark tasks complete only after their required checks. Set `current_step`
   to completed executable tasks and `total_steps` to the executable count.
   Reconcile the Plan's proposed document delta with actual changes.
   Prepare reviewed document changes in the worktree if assigned. Merge
   publishes them. Never write legacy `specs.json`.

## Verification gates

Read [test discipline](references/test-discipline.md) before preparing or
running tests. New cases take at most 10 seconds each including setup, child
work, and cleanup. Record actual per-case timing and behavior. Daily tests use
explicit source-bound preparation and debug/dev/test incremental builds.
Check helpers and cache-miss paths for implicit compilation. Before a unified
test run or its prep builds, check machine-wide test/build occupancy and wait
if busy. Record actual module/scope timings, preparation, execution, cleanup,
wait time and reused evidence separately.

A repair verifies the finding, control and affected paths, then shares a
single affected run on the final repair revision. Broaden a check only when
the changed behavior warrants it. For auto-lang use `cargo t --list` and
`cargo t <group> --select-only` to inspect groups, and `cargo t <group>`
for complete affected groups as needed. Merge owns the frozen affected
union and necessary integration groups. The periodic `cargo t all` is a
separately triggered, single-instance main-checkout batch. Preserve original
oracles, samples, scopes and conditions.

## Route and hand off

| Evidence | Action |
|---|---|
| Equivalent local correction within scope | Record it and revise semantic Plan text if required. Proceed under existing authorization. |
| Design or acceptance contract is inadequate | Record the facts and affected IDs, return `needs_replan` to new, and continue independent approved work. Escalate changes in intent, acceptance, compatibility or authorization. |
| A prerequisite or decision prevents the next dependent action | Return `blocked` with the exact condition and continue unaffected authorized work. |

For authorized automatic repair, respect the user's limit or use at most
three work/review repair cycles. After two failed final reviews, record why
prior checks missed the remaining invariant, then verify the design/oracle
adjustment before another handoff. Repeated attempts require new evidence, a
fix, or a changed condition.

When all work-owned tasks and acceptance are evidenced on committed code,
record `stage: work`, Plan revision, outcome, worktree/branch, commit,
dependency revisions, task/acceptance IDs, test times and pending gates in §9.
Set `execution_done` and hand off to [review](../auto-plan-review/SKILL.md).
Partial or targeted work leaves the Plan `executing`. Keep future
review/merge-owned gates visible for their owners.
