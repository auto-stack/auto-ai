---
name: auto-plan-merge
description: >
  Deliver a reviewed Plan, verify landed code and documents, write the report and status updates,
  archive the Plan, and clean its worktree. Use for /auto-plan:merge or a delivery retry.
---

# /auto-plan:merge — Land, report and archive

Announce the skill. The ordinary entry is a Plan ID/path in the target repo.
Use the shared Plan, formal Review (or a verifiable legacy receipt), worktree
and Git facts. A scheduling model can invoke this directly. If a legacy Relay
run still owns the Plan, hand off its ownership explicitly before a direct run.
Use repository tooling only when it supports the current invocation and
document paths. A tool requiring a Relay run is not a prerequisite for the
direct Git-and-document workflow below. Preserve its underlying delivery checks.

For an already archived Plan, first verify delivered status, historical commit
ancestry and recorded document/checkpoint evidence. Return the verified result
or finish only evidenced pending report, archive or cleanup operations. A
worktree already removed is checked as a completed side effect. Verify the
identity and landed ancestry of any remaining branch before cleanup. A shelved
or unproven archive cannot enter the active landing path.

## Before landing

1. Locate the authoritative worktree and default branch. Require `reviewed`
   and the final pass for the current revision, approved semantic baseline
   (fingerprint or source snapshot), implementation commit, dependencies and
   frozen document delta. Recheck these identities before landing. Check completed
   implementation/review criteria, clean baseline and any required merge gates.
   An internal pass or a missing worktree does not prove delivery.
2. Match actual delivered-contract changes against the reviewed delta. Apply
   only needed changes to the canonical current-behavior section in Design,
   or the existing module Spec while the repository still uses it. Check
   source paths, context, rendered links, referenced acceptance and content
   identity. An existing correct contract or reviewed no-impact conclusion
   needs no manufactured document edit. Design/Roadmap progress updates
   are scoped to what this Plan actually delivers. Return new design decisions
   or changed acceptance to new/review. Never write legacy `specs.json` or
   derived indexes. Index/app availability does not gate source delivery.
3. Prepare and commit the reviewed code/document delivery in the worktree.
   A documentation-only descendant of the reviewed commit is eligible after
   verifying that exact reviewed delta and unchanged implementation and
   dependencies. Material changes return to affected review.
4. Follow repository rules for regression and timing. In auto-lang the
   merge-owned gate is one explicit `cargo t <group> ...` union of complete
   affected groups and required integration groups on the frozen baseline.
   Inspect groups and actual execution receipts. Check machine-wide test/build
   occupancy before prep/runs. Reuse evidence with unchanged code,
   dependencies, config and inputs. A rebase or later change invalidates
   affected evidence. Daily verification uses the
   [test discipline](../auto-plan-work/references/test-discipline.md).
   Keep original test oracles, conditions and actual timing. A required gate
   must pass before landing. Periodic full regression is separately triggered.

## Land and close

Use a single Plan writer and serialize default-branch landing and overlapping
document updates. Preserve unrelated work. Record checkpoints by Plan ID and
revision using actual Git/path/hash evidence. On retry, reconcile with Git
and disk and finish only missing operations.

| Checkpoint | Required proof |
|---|---|
| `prepared` | Reviewed baseline still valid, approved code/delta, canonical targets and expected contents, and gates complete on applicable inputs. |
| `landed` | Before and after rebase check clean state and the repo's guard. Rebase onto the current default branch in the worktree, refresh invalidated evidence, and use `git range-diff` for equivalence and old-to-new mappings when evidence-bound commits change. Land with `git merge --ff-only`. A refused fast-forward returns to the rebase step. Verify the delivered commit on the default branch. |
| `canonical_verified` | Check the reviewed source changes or documented no-impact conclusion against the delivered commit. Capture actual paths/hashes and resolve any conflicting document state before archive. |
| `archived` | Publish the report and status updates, commit the archived Plan, and verify links, actual counts, state and landing identity in version control. |
| `cleaned` | Verify the guarded worktree/branch and owned scratch cleanup or named hold, then commit the final receipt. |

### Review, report and status

- Use the final Review from [review](../auto-plan-review/SKILL.md). Create or
  update a Report in `docs/reports/` or the repo's configured report location.
  Record actual delivered scope, relevant commits, verification outcomes and
  timings, remaining limits and linked review/Plan. Keep per-Plan test tracking
  and concise work/closeout evidence in the Plan. Preserve one body for a
  given review or report, including during recovery of a legacy Plan.
- Update the explicitly affected Design and Roadmap status rows and archived
  links. Distinguish delivered, partial and remaining scopes. Mark a milestone
  complete only when its own conditions are proven. Keep substantive
  source changes inside the reviewed worktree changes. Publish bookkeeping
  under the repository's rules.
- Move the Plan to the repository's actual archive (for example
  `docs/plans/archived/` or auto-lang's `docs/plans/archive/`), using
  `git mv` when tracked. Set `status: archived` after verified landing.
  Set the repository's delivered marker where supported and verify actual
  task counts and references from both sides after the move. Commit the
  report, references and archive bookkeeping on the default branch using
  the repository's prescribed write path. Use §9 for concise checkpoint
  receipts and links. Leave outstanding cleanup explicit.

### Guarded cleanup

- Verify all worktree commits are landed and the tree is clean. Verify the
  resolved absolute target remains inside the intended group. For
  `D:/autostack`, require a fresh
  `pwsh -NoProfile -File D:/autostack/wt-guard.ps1 <worktree>` result of
  clean. Remove only the verified tree, its merged branch and an empty
  group directory. Never bypass link checks.
- Fold durable evidence from scratch before deletion. Keep the required
  command/result summaries and replay inputs in the Plan where the repo
  requires Plan-local evidence. Link formal Review and Report records.
  Build intermediates die with the worktree. Remove only the verified
  Plan-owned scratch scope and update the retention registry
  (`D:/autostack/plan-artifacts/.retention/policy.json` here). Keep a
  named unresolved-issue hold with owner, reason and closure condition.
  Unknown or unregistered scopes are untouched until ownership is verified.
- A cleanup error leaves the delivered archive and pending receipt for
  retry. Never reapply an old delta over newer sources.
- Record affected artifact freshness where the project requires it. Build
  release packages or restart only for authorized deployment work. In
  auto-lang, check [batch due rules](../auto-plan-regress/SKILL.md#due-check)
  after cleanup and route a due batch to regress.

Report the Plan ID/revision, delivery commit, document paths, archive and
cleanup result. Use `pass` when delivery and cleanup are verified,
`needs_fix`/`needs_replan` for affected rework or a changed contract, and
`blocked` with the verified checkpoint and next unresolved action.
