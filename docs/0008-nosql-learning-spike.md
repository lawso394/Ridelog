# ADR 0008: NoSQL store (optional, learning-driven)

**Status:** Proposed (optional spike, not on the critical path)
**Context:** You want to learn NoSQL. SQLite already covers all current needs, so adding a second store is a deliberate learning choice, not a requirement.
**Where it could genuinely fit:**
- Per-second FIT samples from Garmin (time series: heart rate, cadence, power).
- Raw reader output and diagnostics per photo (schemaless documents that evolve as the reader changes).
- The labelled dataset and corrections (JSON documents).
- A content-addressed blob store for images (a key-value pattern, usually just files on disk).
**Where it does not fit:** the core session/bike data, which is relational and benefits from constraints.
**Decision:** TBD. If pursued, pick one bounded use (the FIT samples are the strongest candidate), put it behind its own port, and compare against storing the same data in SQLite.
**Consequences:** Two stores means two things to back up and test. The hexagonal core keeps the experiment isolated and reversible.
