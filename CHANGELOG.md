# Changelog

## 0.0.2

- First registry version, a library crate only: the service is not built or packaged yet. Working version, only lightly tested, may change.
- The 0.7.0 contract: rules as `Decide<Ask>`, `Refusal::from_wire`, typed `CommandKey` / `KindName`; `fs-interfaces` and `fs-rpc` 0.7.0, `fs-types` 0.1.13 from the registry, rust-version 1.95. Written with AI help, Claude Sonnet 5.5.

## 0.0.1

- First package (DS-6): the decision in typed tables (Popolo words), the kinds `resolution`, `poll`, `date-poll`, `decision.record` / `link` / `unlink`, `records.trash`, reading by page, rule R1 for effects. At this step the rules refused everything. `fs-tally` came from its commit then; now 0.4 from the registry.
- Rights v1 (DS-6b): a person records, in person; the owner of the record alone reads, links, unlinks, deletes and restores it (also through a run on their seat) and purges it in person; `decision.record` and `decision.purge` are declared `human_only`. The service brings the port `Owners`; the permit of a run's profile is asked by its receiving end.
- CX-1: the rules ask `Context::in_person` / `Context::in_a_run` and no longer read the context's run field; they decide as before. `fs-interfaces` and `fs-module` 0.5.5 come from the registry.
- Contract 0.6.0 (SECURITY; written with AI help, Claude Sonnet 5.5): the core `DecisionCore` behind the door (`rows@1.0.0`, the six commands, each declared with `object` and `activity`), `contract_version` 0.1.0, feature `maker` with `DecisionMaker` (needs `person`, asks no other module). Rights as before: `decision.record` and `decision.purge` are `human_only`; the door's read word is the owner's. No change is recorded: every revert is refused. Not built yet: words (texts), type description, `decision.open` / `decision.close`.
- Registry versions: `fs-interfaces` and `fs-module` 0.6.1, `fs-rpc` 0.6.0, `fs-objects` 0.2, `fs-types` 0.1.5, `fs-tally` 0.4 (no longer from a git commit). `requires` the module person at least 0.5.0. Written with AI help (Claude Sonnet 5.5, worker).
