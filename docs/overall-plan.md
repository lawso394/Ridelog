# Ridelog: Project Plan

> Working title. Read spin-bike console photos, track sessions over time, log which bikes are good or bad, and help close the distance gap in Garmin workouts.
> Status: v0.1 draft (2026-12-17). Built by hand, slice by slice, as a learning project.

## 1. Vision

After each spin class you photograph up to three console screens. Ridelog turns those photos into structured session data on-device, lets you correct any misreads, and builds a long-term picture of your performance. It also keeps a log of individual bikes (e.g. "Bike 45 at St Leonards") so you know which to avoid, and it uses console distance to help complete the matching Garmin activity.

## 2. Goals and non-goals

**Goals**
- Capture console stats per session (kcal, km, elapsed time; watt, RPM and speed max/avg; time in FTW power zones) from photos, fully offline and on-device.
- Track trends and derived metrics over time, combining console data with Garmin data (e.g. heart rate vs power).
- Keep a dated log of bike condition and a manual preference order per studio.
- Make the Garmin distance gap easy to close (matching sessions to activities; manual entry as the guaranteed floor).
- Practise: Rust (domain modelling, error handling, testing, async, SQL, image processing, FFI), hexagonal/DDD architecture, Android UI.

**Non-goals (for now)**
- Cloud hosting or cloud ML.
- Multi-user, auth, sync (later slice, if ever).
- The newer ICG console layout / three-zone variant.
- Replacing Garmin Connect or building social features.

## 3. Working agreements

- **You write the code.** This plan holds design questions, concepts and outlines. Snippets and skeletons only, never full files.
- **Vertical slices.** Every slice ends with something usable end to end, even if it is only a CLI command.
- **Definition of done (applies to every slice):**
  1. The slice's behaviour can be demonstrated end to end.
  2. Domain rules have unit tests; adapters have integration tests.
  3. Error and edge cases listed in the slice doc are handled, not just the happy path.
  4. `cargo fmt`, `cargo clippy` (no warnings) and `cargo test` pass.
  5. The slice doc is updated with what actually happened; an ADR exists for any hard-to-reverse decision.
  6. Leftovers and stretch goals are captured as GitHub issues.
  7. Three-line learning note: what I learned, what surprised me, what I'd do differently.
- **Backlog:** GitHub issues with labels `slice-NN`, `stretch`, `spike`, `bug`.
- **Spikes** are time-boxed experiments that end in an ADR or a go/no-go note, not production code.

## 4. Domain glossary

| Term | Meaning |
|---|---|
| Session | One class ride by you. The core aggregate. |
| Console summary (W1) | kcal, km, elapsed time. Always present. |
| Console stats (W2) | Max and average watt, RPM, km/h. Optional. |
| Zone times (W3) | Time and % in five power zones (white, blue, green, yellow, red). Optional. |
| FTW | Functional threshold wattage, the number the bike uses to define zones. Entered by hand at bike setup each class; assumed 220; not visible in photos. |
| Zone | A band of power as a % of FTW. White < 55%, blue 56-75%, green 76-90%, yellow 91-105%, red 106-150+%. |
| Bike | A physical bike identified by studio + number. |
| Bike note | A dated observation about a bike (tag(s) + free text). |
| Class info | Instructor and class type for a session. |
| Garmin activity | The indoor cycling activity recorded by your watch (has heart rate; distance is 0). |
| Match | A link between a Session and a Garmin activity, by timestamp window. |

## 5. Data rules (candidate invariants)

These are what make "read from a noisy photo" trustworthy. Each should become a tested domain rule.

1. If W3 is present, the five zone times sum to the elapsed time on W1 (held exactly in the sample photos).
2. Zone percentages sum to about 100 (allow rounding).
3. Average watts must be plausible given the time in each zone and the max watts.
4. Max >= average for watt, RPM and speed.
5. km / elapsed hours is close to the average km/h (observe how the console rounds or truncates).
6. FTW is stored per session. Zone boundaries in watts are derived from it, never stored, so changing FTW later does not corrupt history.
7. A session needs only W1. W2/W3 are optional, and validation that needs them runs only when present.
8. Console elapsed time and Garmin elapsed time will differ (console may be paused when photographed). Matching never requires equal durations.
9. The photos of a session can arrive in any order, be duplicated, or be retaken. A photo's screen type (W1/W2/W3) is determined from its content, never from its position in a sequence.

## 6. Architecture direction

Hexagonal (ports and adapters) with a UI-agnostic core. The UI stack is deferred on purpose (see ADR 0007).

```
Driving adapters:   CLI  |  Desktop UI  |  Android UI
                          |
                 Application layer (use cases)
                          |
                 Domain (Session, Bike, rules)
                          |
Ports (driven):   SessionRepo, BikeRepo, ImageReader, ImageStore,
                  ClassInfoProvider, GarminSource, Clock
                          |
Driven adapters:  SQLite, filesystem, reader impls, web fetcher, FIT parser
```

Suggested (not prescribed) crate split: domain, application, one crate per adapter family, and a CLI binary. Decisions are recorded as ADRs in `adr/`.

## 7. Slice index

| # | Slice | Outcome | Depends on | Risk |
|---|---|---|---|---|
| 00 | Walking skeleton | Workspace, domain types, in-memory repo, CLI add/list | none | Low |
| 01 | Persist sessions | SQLite, full console model (W1/W2/W3), validation, CRUD | 00 | Low |
| 02 | Bikes and bike log | Bike identity, dated notes, manual preference order | 01 | Low |
| 03 | Image reading (CLI) | Photos to structured readings, with accuracy harness | 01 | **High** |
| 04 | Bulk ingest | Import years of photos, group into sessions, review queue | 03 | Medium |
| 05 | Class info | Instructor and class type: manual with autocomplete; web lookup spike | 01 | Medium |
| 06 | Stats and derived metrics | Trends, per-bike comparisons, derived metrics | 01 (better with 04) | Low |
| 07 | Garmin | Matching by timestamp, FIT import, distance-assist workflow | 01 | Medium-High |
| 08 | First UI (desktop) | Review/correct screen and visualisations | 03, 06 | Medium |
| 09 | Android capture app | In-app guided capture, edit before submit | 03, 08 | Medium-High |
| 10 | Sync and multi-user | Phone/desktop sync, optional auth | 09 | Medium |

Slices 00-03 are written in detail; later ones are stubs to be refined when reached.

## 8. Open questions register

1. UI stack: Tauri + React, Rust core + Kotlin/Compose, or React Native + Rust module (ADR 0007, decide at slice 08, may try more than one).
2. Most archived photos were taken inside Facebook Messenger, so the copies live there and metadata is often stripped or replaced. Where do reliable capture times come from (Messenger data export timestamps, file times, EXIF)? Spike in slice 04.
3. Image retention: leaning towards originals on desktop only and thumbnails (or nothing) on the phone. This implies a phone-to-desktop transfer path (ADR 0002). Whether a NoSQL store belongs anywhere is ADR 0008.
4. Garmin write-back feasibility (spike in slice 07). Floor: enter distance manually in Garmin Connect.
5. Class timetable data source (spike in slice 05).
6. Is the 220 FTW valid? Stretch: estimate it from your own data.
7. Studio naming and identity for bikes (free text vs a known list).

## 9. Risks

- **Glare and angle in photos.** Mitigation: ground-truth dataset first, harness before cleverness, guided capture later.
- **Android toolchain complexity** (cross-compiling native image libraries). Mitigation: keep the reader behind a port; prefer pure-Rust options where practical.
- **Garmin integration may be impossible to automate.** Mitigation: manual floor from day one.
- **Unreliable timestamps on archived photos.** Mitigation: a time-source spike in slice 04; unresolvable photos go to the review queue.
- **Scope growth.** Mitigation: slices are the unit of scope; everything else goes to the backlog.
