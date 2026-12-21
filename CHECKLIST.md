# Checklist: fs-module-decision

What is left to complete THIS repo. Tick the existing line in the same commit that does the work.

- [ ] Forms: `catalog/forms.json` has one forms row (`rows`, version 1.0.0). More forms are needed by the program fs-surveys (to be named with that program's card).
- [ ] The keys `decision.*` (record, link, unlink, delete, restore, purge) are in this module's declaration but not yet in fs-kernel-interfaces; keys commit in interfaces 0.7.1 (fs-kernel-interfaces).
- [x] 2026-12-14 `human_only` on `decision.record` and `decision.purge`: checked in `catalog/commands.json` and covered by the test `the_declaration_says_human_only_for_exactly_the_persons_own_commands`. Re-check at the 0.7.1 contract.
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [ ] Program `fs-surveys` (repo FreeSynergy-Net/fs-surveys) depends on this module; keep both in step.
- [ ] Build and package the decision service (today only the library crate is served). Owner: C7.
- [ ] 21.12. Build the decision service · Only a library crate is served; no service, no opening or closing of a vote
- [ ] 21.12. Choice of procedure per decision kind (join, extend, decide) · Procedures selectable per decision kind: consensus, majority, consent, ranking, single decision (ADR 0087 addendum for fs-decisions, fs-tally); threshold as percent or absolute is one procedure; a rule bot without AI only carries out the result; open: procedures that cannot be computed for a yes/no join (question 19) (decision needed)
- [ ] 21.12. Counting library fs-lib-tally has no wiki page · The page names it as the counting home; its state is not visible here
- [ ] 21.12. Decision kind operator: ChanceSource port and commit-reveal object · Port ChanceSource and the first object commit-reveal (security module, full review before release); the standard method of a decision is data of the module; the module refuses to save tally.consensus for ranking or score
- [ ] 21.12. Decision kind ruling (DC-9) · The decision kind gives a ruling per single decision; the effect runs only when granted
- [ ] 21.12. Decision kinds as objects · Resolution (binding, AI never), poll (AI only if switched on, own category), admission and join (AI never, threshold), widen (same threshold rule), date poll (availability rule); each object gives the electorate, AI rule, allowed procedures and effect
- [ ] 21.12. Decision module split (DS-0 to DS-8): decisions logic lives in fs-forms-core in fs-kernel-forms (8,693 lines); it moves to this module with objects for procedures (registry), question kinds, conditions (Condition), participation kinds (security) and DecisionKind; first kinds resolution, poll and date-poll; build after GX-F1 and SM-1; DS-0 first
- [ ] 21.12. Decision module: contract_version missing in the catalog (decision module part) · Its catalog entry lacks contract_version and it must come in the next release, else the starter refuses it as too old
- [ ] 21.12. Decision pin back to the registry (tally 0.4 and interfaces 0.5.5), no tag before registry versions · open
- [ ] 21.12. Decision standard: answer is Yes(object), No(reason), Nothing or NotYet; cards DC-8, DC-9 and DC-11 in 0.7.0 · open
- [ ] 21.12. Decision types rule, corrected 30.11. · The earlier wording (AI may vote in binding decisions) was wrong; corrected: no AI in binding group decisions ever; AI only in surveys when switched on; supervised accounts may vote, the setting is adjustable by the supervisor, and their results are shown as their own category; detailed results; groups can be combined freely
- [ ] 21.12. Decisions and appointment finding: reference dossiers, preferably commercial tools (Doodle, TimeTree which waiting users asked for, Calendly, Scheduling Poll and others) · Voting must be embeddable as a component in every program (appointment, message, task); check standards VFREEBUSY and iTIP, VPOLL (draft) and JSCalendar; user 30.11., important for calendars
- [ ] 21.12. Decisions as a module (decisions and votes, extendable) · Date finding is a facet; result charts as forms and components; calendar supplies free times and takes the result back as an event reference, no copy (user clarification 23.11.)
- [ ] 21.12. Decisions cut: contract, module service and data package, no program code · decisions = contract plus module service plus data package, no program code; the own counting in fs-decisions-simple/grid.rs goes in favour of fs-tally; fs-tally and fs-ballot stay separate libraries; no build yet, order after the groups and calendar pictures
- [ ] 21.12. Decisions program has no main branch yet, only a preview branch with sample data · Blocker; same fact as the decisions conversion line, see fs-decisions card
- [ ] 21.12. DS-3 logic.set and DS-4 participation: landing requested for each (commit 8225815c, main d9b213b9) · open: landing confirmation missing
- [ ] 21.12. DS6b-1: rights rows for form.read and change.watch missing · Behind fs_rpc::Guarded even the owner reads nothing; both are "owner, also a run on the owner's place", record-bound.
- [ ] 21.12. DS6b-T2: test for a context that is not Caller::Connection but has a live link · Cannot be built yet, only one Caller exists; due when a second Caller comes.
- [ ] 21.12. Forms beyond the one rows form · The module has one forms row; more forms are needed by the surveys program (to be named with that program's card)
- [ ] 21.12. Library crate only, no service · the decision module has no service yet and the survey window does not need one
- [ ] 21.12. Lot as fallback for a tie at a closed decision · The decision module asks the lot module at creation and at a tied close; a kind without a source says a tie is not decided by lot; no seed handling in this module
- [ ] 21.12. New module fs-module-decision (decide, with decision kinds as objects) · Part of the decisions and surveys cut; first kinds resolution, poll and date-poll; admission, join and widen after the group rights.
- [ ] 21.12. Open and secret votes: transfer staging G2, G3, G4 · G2 is follow the recommendation for open votes; G3 only after a security review of the ballot box; G4 only noted
- [ ] 21.12. Own module: standard check for votes and free times · Use AS2 Question (oneOf and anyOf, closed) for votes; VFREEBUSY (RFC 5545, section 3.6.4) and JSCalendar (RFC 8984) for free times
- [ ] 21.12. Participation kinds in decisions: motion, vote, support, transfer · Transfer (liquid delegation, revocable, passable) as a new kind plus its resolution in the tally library
- [ ] 21.12. Popolo Format object for the decision record · Part of the DS-2 proposal; the open-standard look is done (Popolo words); no standard for procedures or ballots.
- [ ] 21.12. Random choice as a decision procedure · random choice between options becomes a selectable procedure in decisions, checkable like the lot; carry into the participation cut
- [ ] 21.12. Six decision keys missing · record, link, unlink, delete, restore and purge are not in the interface keys; they block nothing for the survey window and are added additively later, one line each
- [ ] 21.12. Supervised accounts "can vote" switch · The supervisor's switch is asked of the person module before the electorate of any kind; one rule in the module, not per kind
- [ ] 21.12. Default branch is not main in three repos · PRs in fs-module-decision, fs-decisions and fs-server target a branch without the trigger, so the checks do not run · proposed repo: fs-module-decision, fs-decisions, fs-server
