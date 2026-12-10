---
name: auto-plan-goal
description: >
  Deliver one existing authorized Plan end-to-end in the current session or goal.
  Use for /auto-plan-goal PLAN-NNN or when asked to complete a specific Plan.
  Delegates stage decisions to the ordinary auto-plan skills.
---

# /auto-plan-goal — Deliver one Plan

Announce the skill. This is a convenience entry for the scheduler or user.
Use an existing host goal when the user has requested one. Otherwise drive
the Plan in the current session. The authorization to deliver the named Plan
covers its agreed scope and work → review → bounded repair → merge. Escalate
only material changes to intent, acceptance, compatibility or authorized
actions. Confirm one current Plan owner, including any legacy run that may
still hold ownership.

## Schedule from durable records

- Read the active Plan and §9, latest Review/Report where applicable,
  delivery receipts and actual Git/worktree state. Reconcile interrupted
  writes before resuming. Reuse the authoritative tree and approved baseline.
- For a queue, the scheduling model reads Roadmap order and dependency
  completion conditions, then selects dependency-ready Plans. Run sequentially
  by default. If repository rules allow parallel slices, require distinct
  write ownership, compatible resource schedules and isolated worktrees.
  Serialize overlapping changes and default-branch landing. A Roadmap status label alone cannot prove a
  prerequisite was delivered. Use the receipt required by the dependency.
- Invoke the applicable stage skill directly and follow its rules. Stage
  ownership is transferred through Plan receipts and Git facts. Keep repair
  limits across resumes. Keep dependencies and remaining checks visible.

| Verified state | Next stage |
|---|---|
| Authorized `drafting` or resumable `executing` | [work](../auto-plan-work/SKILL.md) |
| `execution_done` | [review](../auto-plan-review/SKILL.md), including the assigned final reviewer after internal pass |
| `reviewed` with valid final pass | [merge](../auto-plan-merge/SKILL.md) |
| `needs_fix` | work, then affected review |
| `needs_replan` | [new](../auto-plan-new/SKILL.md) for the bounded revision, then affected work/review. Route an upstream decision through [design](../auto-plan-design/SKILL.md) if applicable. |
| `archived` | Verify delivered vs shelved; resume only evidenced pending closeout for delivered work. |

Use the requested repair limit or the work skill's default of three. Apply
its two-failed-final-reviews diagnosis before another repair. Stop blind
retries when findings and evidence are unchanged. When an actual decision
blocks work, preserve the verified state and ask once with the exact
decision and remaining step. Follow the host's goal lifecycle when a goal
exists. Record new evidence or a concrete blocker in the Plan's §9 as work
progresses. Completion means verified landing, archive and cleanup, with
the relevant Report/Review and any batch follow-up status.
