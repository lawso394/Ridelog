# ADR 0002: SQLite for data, files for images

**Status:** Accepted for data; image retention policy open
**Context:** Single user, offline, small data. Photos are large and not queried. Old photos mostly live in Facebook Messenger.
**Decision:** Store structured data in SQLite. Store photos as files on disk, referenced by path or content hash.
**Open: retention.** Leaning towards originals on desktop only, with thumbnails (or nothing) on the phone.
**Consequences:**
- The DB stays small regardless of photo policy.
- Desktop-only originals need a phone-to-desktop transfer path. Until sync exists (slice 10), either the phone keeps originals or you add a simple manual export.
- A phone-side thumbnail is enough for the edit screen and for re-checking a read.
- Whether a second, NoSQL store belongs in the design is a separate, learning-driven question: see ADR 0008.
