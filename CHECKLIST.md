# Checklist: fs-module-decision

What is left to complete THIS repo. Tick the existing line in the same commit that does the work.

- [ ] Forms: `catalog/forms.json` has one forms row (`rows`, version 1.0.0). More forms are needed by the program fs-surveys (to be named with that program's card).
- [ ] The keys `decision.*` (record, link, unlink, delete, restore, purge) are in this module's declaration but not yet in fs-kernel-interfaces; keys commit in interfaces 0.7.1 (fs-kernel-interfaces).
- [x] 2026-12-14 `human_only` on `decision.record` and `decision.purge`: checked in `catalog/commands.json` and covered by the test `the_declaration_says_human_only_for_exactly_the_persons_own_commands`. Re-check at the 0.7.1 contract.
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [ ] Program `fs-surveys` (repo FreeSynergy-Net/fs-surveys) depends on this module; keep both in step.
- [ ] Build and package the decision service (today only the library crate is served). Owner: C7.
