---
name: auto-plan-review
description: >
  Independently verify a Plan against its acceptance contract and committed implementation.
  Use for /auto-plan:review, final or phase acceptance, or a focused re-review.
  Records a verdict bound to revisions and checks the proposed document delta.
---

# /auto-plan:review — Verify the Plan and code

Announce the skill. Start with the shared Plan, acceptance and work handoff,
then inspect the actual changed code and targeted tests in the existing
Plan worktree. Read upstream sources when needed to resolve a conflict,
clarify a documented boundary, or check a proposed document delta.

## Freeze the baseline

- A final review starts from completed work with verified work-owned criteria
  and no known unresolved required checks. Verify the claim in the Plan and
  the actual committed tree. Report missing work or run a requested partial
  review without granting final pass.
- Resolve worktree ownership, path, branch, base, exact HEAD, approved Plan
  revision and semantic fingerprint or approved contract snapshot, and
  dependency/config/input identities. Inspect status for
  uncommitted implementation. Pause implementation writes and recheck the
  baseline before recording a verdict. A semantic revision, changed inputs,
  or changed code invalidates affected evidence.
- Review independently of implementation when authorized and available.
  Identify the actual reviewer and limits. An implementation-session check
  cannot replace a distinct assigned final reviewer. Review uses the same
  committed worktree, with a separate context when available. For a
  historical or missing-tree case, verify ancestry and recorded identity.
- Record `review_scope: internal | final | phase`. An internal pass only
  hands off to the assigned final reviewer. A phase pass is bound to its
  scoped commit, requires the phase gate before landing, and leaves the
  overall Plan executing.

## Inspect the results

1. Map each applicable `AC-*` to a verifiable result, path/assertion, and
   covered baseline. Inspect affected call sites, actual public entrypoints,
   omitted or deferred requirements, and repository-required health checks.
   For high-risk work, test a distinguishing counterexample and accepted
   control, and check representative states sharing the same invariant.
   A test total, checkbox or executor summary is insufficient on its own.
2. For a repair, start from the concrete finding, its replay inputs and the
   repair diff. Reproduce affected counterexamples, check their common cause
   and accepted controls, and reuse identified unaffected evidence. Expand
   to a module or integration path only when the mechanism warrants it.
   The [verification contract](../auto-plan-new/references/verification-contract.md)
   has examples of stronger behavioral checks and findings.
3. Apply [test discipline](../auto-plan-work/references/test-discipline.md).
   Require actual behavior and timings for new cases, including setup, child
   work and cleanup. Missing timing or a case above 10 seconds needs repair.
   Review explicit debug/incremental preparation and reachable implicit
   builds, including cache-miss paths. Check machine-wide occupancy before
   unified verification or prep builds. Record actual module/case time and
   exclusions, and distinguish prior evidence from this run.
4. Leave remaining closeout gates to their named owners. In auto-lang,
   examine the explicit frozen affected fixed-group union and integration
   closure for merge. Use targeted replays and affected groups in review.
   The periodic full batch is separate. A selection-only result or an
   omitted conditional check does not establish a passing execution.
5. Verify each proposed `SD-*` against the approved Plan, actual behavior and
   canonical source section, or confirm no delivered-contract change.
   Review separately declared Design/Roadmap status updates and their
   scope. A real interface/behavior change needs a durable current contract,
   in Design under the new layout or at the repository's existing canonical
   source during migration. Finalize `supersedes_spec_components`,
   `new_spec_components`, and `touched_goals` where the repo consumes them,
   using its actual source paths and goal IDs. Route a substantive change to
   the approved contract through revision before granting pass. Legacy
   `specs.json` writes are a finding. Publication belongs to merge.

## Record the verdict

Write the formal Review under `docs/reviews/` or the repository's configured
review path. Follow its write-ownership rules. If the Review is authored in
this worktree, commit the review document separately and identify that
commit as documentation-only. Keep the implementation's `reviewed_commit`
fixed. Preserve existing review links and history. Include Plan ID and
revision, scope, reviewer identity/limits, worktree/branch, base and exact
`reviewed_commit`, approved semantic baseline, dependencies,
acceptance/evidence map, measured checks,
findings or remaining limits, frozen document delta, and pending closeout
gates. A finding identifies the violated criterion/invariant, replay input
and expected/actual outcome, relevant paths, and minimal follow-up checks.
Fold durable repro details out of temporary scratch. In the Plan's §9,
record the concise `stage: review` receipt, outcome, baseline, affected IDs,
next action and a link to the formal Review. Avoid duplicating its body.

| Verdict | Plan state and next action |
|---|---|
| Final `pass` | `reviewed`. Merge owns only explicitly pending closeout gates. |
| Internal `pass` | `execution_done`, then assigned final review. |
| Phase `pass` | `executing`, then phase gate and scoped landing as agreed. |
| `needs_fix` | `executing`, then work on reproducible findings. |
| `needs_replan` | `executing`, then new for the invalid contract or missing decision. |
| `blocked` | Record the exact dependency/decision and affected stage before resuming. |

On a non-pass reopen affected tasks and evidence, recompute completion counts,
and retain unaffected progress and review history. No code fixes or merges
during review. [Work](../auto-plan-work/SKILL.md) defines bounded repair.
