---
name: auto-plan-new
description: >
  Create or revise a self-contained implementation Plan from an agreed design, roadmap slice,
  and repository evidence. Use for /auto-plan:new, a new Plan, or a bounded needs_replan revision.
---

# /auto-plan:new — Write the execution contract

Announce the skill. Resolve the requested outcome and repository conventions.
Use [design](../auto-plan-design/SKILL.md) first when material product, architecture,
compatibility, or roadmap decisions are unresolved. A well-scoped local change
can start from the requirement, existing behavior, and the affected code.

## Establish the slice and file

- Read the relevant Design sections, primary Roadmap item when applicable,
  delivered contract, code, tests, and repository rules. Record source
  paths/sections and the observed implementation baseline. Flag conflicts
  between approved intent and current behavior. Resolve consequential gaps or
  assign a bounded investigation before dependent work.
- Use the actual repository paths, including older design, roadmap, and archive
  layouts. Reuse a matching active Plan only after confirming its identity and
  scope. Preserve its progress and prior reviews.
- Use the repository's Plan allocator when available. Otherwise inspect active
  and archive paths, allocate the next unique numeric ID, and recheck/create
  without overwrite under one writer. Honor the local numbering convention,
  including IDs above 999 where supported.
- Write the shared Plan on the repository's designated checkout. Record the
  authorization already given, allowed repositories/actions, and any real
  decisions still needed. Drafting has no implementation side effects.

## Make the Plan executable

Keep repository template and parser compatibility. The standard sections are
`0. 变更摘要`, `1. 目标`, `2. 架构方案`, `3. 技术栈`,
`4. 需求分析与背景调查`, `5. 详细设计`, `6. 测试设计`,
`7. 验收标准`, `8. 执行步骤`, `9. 复审记录`, `10. 待澄清事项`.
Preserve existing frontmatter, including `plan_id`, `status`, `plan_revision`,
`current_step`, `total_steps`, and repository-consumed Spec impact fields
(`supersedes_spec_components`, `new_spec_components`, `touched_goals`).
Keep their repository-defined meanings. Do not invent goal IDs or a new status.

| Location | Content |
|---|---|
| §4 | Link the Design, Roadmap item, and existing contract when applicable. Give the observed baseline, dependencies, platforms, authorized scope, and any concurrent Plan ownership that affects the slice. |
| §5 | State decisions, affected entrypoints, compatibility, constraints, and boundaries. Under `### 规范增量` record each delivered-contract change with a stable `SD-*` ID, exact source path, before/after behavior and relevant `AC-*`. Record the reason when there is no contract change. List intended Design/Roadmap status updates separately in the Plan text. |
| §6–7 | Record test cases and commands, fixtures/platforms, expected observables, key failure cases, and coverage limits. Give acceptance criteria stable `AC-*` IDs. Identify the work, review, or merge owner and mark proposed checks as unexecuted. |
| §8 | Give each independently verifiable task a standalone checkbox such as `- [ ] T-01 …`, its owner stage, dependencies, verified paths/symbols or labeled new files, expected outcome, and linked checks/criteria. Provide the intended worktree/branch and indicate what to register in a native task tracker where available. |
| §9–10 | Record stage handoff and verification history in §9. Give each unresolved correctness decision an owner and unblock condition in §10. |

Write the decisions and verification detail the executor needs into the Plan.
Links support provenance and targeted follow-up. Test implementation belongs
in test code, and per-Plan test tracking stays in the Plan. For high-risk
compiler/IR, lifetime, transaction, or multi-consumer changes, apply
[verification-contract.md](references/verification-contract.md) to capture
the real producer/consumer paths, distinguishing assertions, and negative
controls. Where the repo uses dedicated stage verification, name the actual
group IDs and owner. For auto-lang, work/review use targeted checks and
affected fixed groups, merge owns the frozen affected union, and the periodic
full batch has its separate due check.

Plan contract deltas can target a Design section with the current behavior in
repos adopting the five-source layout. Where the project or a still-active
delivery tool requires legacy `docs/specs/` paths, keep valid legacy fields
and target paths for that route. Design/Roadmap status updates alone do not
require a synthetic Spec delta. Keep the existing heading and fields for
compatibility. Never write legacy `specs.json` or derived index files.

## Revisions and handoff

Increment `plan_revision` for semantic changes to the contract, including its
tasks, acceptance or document delta. Progress, evidence and receipts leave it
unchanged. Preserve unaffected completed work, and mark affected evidence
stale. Fold a path or equivalent implementation correction into the contract
within existing authorization. For a change to agreed scope, acceptance,
compatibility, authorized actions or budget, obtain the missing decision
before dependent work. Keep an in-progress Plan `executing` after revision
and reopen affected `execution_done` or `reviewed` work before revision.
Use a new Plan for new work after archival.

Check that a fresh executor can start the next task and that an independent
reviewer can reconstruct acceptance. Record `stage: new`, Plan ID/revision,
`outcome: pass | blocked`, and `next: work` or the precise unblock action
in §9. When approved, identify the semantic baseline by its repository
fingerprint or the specific approved source snapshot and sections. Honor
existing authorization for the handoff.
