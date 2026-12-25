ADR-002: Workout domain rules
Date: 2026-12-25
Slice: 1.1
Context
Every workout feeds trend data, so an impossible value saved once distorts every later chart. Values arrive from two noisy sources: hand entry and a reader that will sometimes misread a digit or drop a decimal point. The rules must stop impossible data without blocking data that is merely unusual. ADR-001 defines the aggregate these rules protect.
Decision
1. Hard rules are enforced by the domain constructors. A violation stops the save.
• kcal, km and elapsed time must each be greater than zero. The bike records them, so a zero is a misread.
• Numeric values must be finite and not negative (no NaN, no infinity).
• Elapsed time must not exceed 6 hours (a double class is the longest plausible ride).
• Zones cannot be attached to a workout that has no FTW. This rule lives on the Workout root, because it spans two parts.
2. Soft checks live in the application layer. Suspicious values do not stop a save. They are reported to the user, who validates the input manually before saving. The flow has two steps: check (returns the readings and any findings), then confirm and save.
3. FTW default. FTW is optional on a workout. When none is supplied, the application layer resolves a configured default and passes the domain an explicit value. The workout stores that value, so a later change of the default never alters existing workouts.
4. Domain errors are returned, not thrown. Constructors return Result with a typed error enum named in domain language. Panics are reserved for bugs. The CLI turns a typed error into a message and a non-zero exit code.
5. Representation for now. km is a float. kcal and elapsed time are whole numbers. The km type stays behind its own wrapper so the representation can change.
Open questions
1.  Thresholds for the soft checks: believable range of implied average speed (km divided by elapsed hours), believable range of kcal per hour, the soft limit on elapsed time, and a minimum plausible elapsed time.
2.  Error granularity: one variant per rule, one per field, or a single error carrying a list of problems. Should two failures at once be reported together?
3.  Should a start time in the future be rejected?
4.  Timezone handling: store a UTC instant and convert at the edges using a configured default timezone (assumed, to be confirmed).
5.  Should a saved workout record how it got there (typed by hand, read and confirmed, imported unreviewed)?
6.  Revisit the float for km before persistence (slice 2), since changing it after data is stored needs a migration.
Consequences
Positive
• An impossible workout cannot exist, so trend data stays clean.
• A misplaced decimal point is caught by the implied-speed check before it reaches the data.
• The domain stays small: it guarantees validity and leaves advice to the application layer.
Negative or to manage
• Soft checks protect only when a person reviews them. Bulk import must send unreviewed readings to a review queue, never straight into saved data.
• A float distance needs a validating constructor and care when comparing values in tests and totals.
• Hard limits are a judgment: a legitimate ride above the cap is rejected until the cap is changed.
Alternatives considered
• Soft checks as domain warnings: rejected. It would force every constructor to return warnings alongside a value, and the review step already exists.
• Panicking on invalid input: rejected. A panic cannot be handled the way a returned error can, and it would crash the CLI on a typo.
• Integer tenths of a kilometre for km: deferred. It makes illegal values harder to express but costs conversion at the edges.