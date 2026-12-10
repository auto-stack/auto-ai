---
name: auto-plan-design
description: >
  Discuss a requirement and maintain the project's long-term design and delivery roadmaps.
  Use for /auto-plan:design, design decisions, roadmap revisions, or splitting a major
  requirement into Plan-sized deliverables. Existing approved designs can go directly to auto-plan-new.
---

# /auto-plan:design — Develop the design and roadmap

Use this skill when a requirement needs product or architecture decisions, spans
multiple Plans, changes shared semantics or compatibility, or revises delivery
priorities. Announce the skill and follow the repository's documentation and
worktree rules. A discussion can end with decisions and open questions.

## Find the sources

Specs is the collective name for these documentation sources. Use the repository's
current paths and conventions. The following are the defaults for new sources.

| Source | Default path | Owns |
|---|---|---|
| Design | `docs/designs/` | Long-term architecture, decisions and constraints, delivered behavior, proposed changes |
| Roadmap | `docs/roadmaps/` | Version or topic scope, ordered deliverables, dependencies, milestone exit conditions |
| Plan | `docs/plans/` | Implementation contract, test and acceptance tracking, progress and handoff |
| Review | `docs/reviews/` | Independent verdict and reproducible findings bound to a Plan revision and commit |
| Report | `docs/reports/` | Delivered scope, verification results, remaining work and limits |

Existing repositories may use `docs/design/`, root-level roadmap files, legacy
`docs/specs/` sources, or a different archive path. Follow their registered
entries and links. Migrate paths separately once the repository and tools
support the new layout. Keep one authoritative source for each claim.
Use Git-tracked documents. The application derives its views and indexes.
Never write legacy `specs.json` or manually maintain derived index files.

## Resolve the requirement

1. Read the requested topic, relevant Design sections, active Roadmap entries,
   and any delivered contract needed to understand the baseline. Inspect code
   and tests where a design decision depends on observed behavior.
2. Capture the user outcome, scope, key constraints, compatibility commitments,
   and unresolved decisions. Discuss material alternatives when a decision needs
   one. Keep unapproved choices visibly proposed.
3. Update the existing topic Design and its maintained entry when appropriate.
   Record accepted decisions and rationale. Show which behavior is currently
   delivered and which is proposed, including relevant version or platform
   boundaries. Preserve existing callers' contracts until evidence supports a
   transition.
4. Update the affected Roadmap entries. A project can have version and topic
   roadmaps at the same time. Give each deliverable one primary progress entry
   and let other views link to it. Record dependencies, execution order,
   completion conditions, and remaining work. Express parallel eligibility
   only where deliverables and write ownership are independent. Candidate
   items carry no delivery commitment or automatically allocated Plan ID.

## Handoff

Give [new](../auto-plan-new/SKILL.md) the Design sections, primary Roadmap item,
intended slice, prerequisite evidence, and decisions still open. Enough should
be settled to define observable acceptance or assign a bounded investigation.
Create a Plan only when requested or already in scope. Implementation and
delivery follow the stage skills under the user's existing authorization.
