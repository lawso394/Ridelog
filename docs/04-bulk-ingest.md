# Slice 04: Bulk ingest

> Stub. Refine into a full slice document when the previous slices are done.

**Goal:** Import years of archived photos, group them into sessions, and review the uncertain ones.
**Depends on:** 03

## Likely scope
Get photos out of Messenger and establish a trustworthy capture time for each (spike: Messenger data export timestamps versus file times versus EXIF); classify each photo as W1/W2/W3 by content, not by order; group photos into sessions by time proximity, tolerating any order, retakes and missing screens; a review queue for low-confidence or rule-violating sessions; keep originals according to the storage policy.

## Design questions
Where do capture times come from, and how do you handle photos with none? How do you tell a retake from a new session? Idempotent re-import: how?

## Definition of done (draft)
Standard DoD in PLAN.md, plus: Backfilled history of real sessions; re-running import creates no duplicates.

## Stretch goals and issues
To be written when this slice is reached.
