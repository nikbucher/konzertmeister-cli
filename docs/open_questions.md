# Open Questions

Questions about the specification that the specification does not answer yet. A question is `Resolved` only when
the answer is in the specification itself; **Resolved in** names where. Resolved and withdrawn questions stay as
history.

## OQ-001: How does the Konzertmeister API combine several `--tag` values?

**Element:** UC-002 BR-006
**Raised by:** /use-case-spec, 2026-10-28
**Blocking:** No
**Status:** Open

BR-006 lets the admin repeat `--tag`, and the CLI passes all tags to the Konzertmeister API. The M2M OpenAPI
specification (`AppointmentM2mFilterInputDtoV4.tags`) documents the list but not how its entries are combined.
Readings: (a) an appointment matches when it carries at least one of the tags; (b) it must carry all of them.
Until this is answered, a test can check only that the tags are passed on, not which appointments come back.
To settle it: ask Konzertmeister support, or list with two tags against an association whose appointments carry
only one of them.
