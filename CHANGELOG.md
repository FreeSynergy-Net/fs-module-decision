# Changelog

## 0.0.1 (not released)

- First package (DS-6): the decision in typed tables (Popolo words), the kinds `resolution`, `poll`, `date-poll`, `decision.record` / `link` / `unlink`, `records.trash`, reading by page, rule R1 for effects. At this step the rules refused everything. `fs-tally` 0.3.0 from its commit until it is in the registry.
- Rights v1 (DS-6b): a person records, in person; the owner of the record alone reads, links, unlinks, deletes and restores it (also through a run on their seat) and purges it in person; `decision.record` and `decision.purge` are declared `human_only`. The service brings the port `Owners`; the permit of a run's profile is asked by its receiving end.
- CX-1: the rules ask `Context::in_person` / `Context::in_a_run` and no longer read the context's run field; they decide as before. `fs-interfaces` and `fs-module` 0.5.5 from their landed commit (`6445ad9a`) until they are in the registry.
