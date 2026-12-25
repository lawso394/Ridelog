# ADR-001: Definition of Workout Aggregate and Domain Model
**Date:** 2026-12-25
**Slice:** 1.1
## Context
The application records spin-bike workouts from saved console photos. The console shows three screens (W1, W2, W3), which give a summary, max/average figures, and time in power zones. Several rules span those parts: zone times must sum to the elapsed time, average watts must be plausible given the zones, and max must be at least the average.
Each workout is performed on an associated bikes which is used across many workouts. They accumulate notes and subjective ratings over time (safe to ride, seat drops, and so on).
## Decision
The aggregate root is **Workout**: a single ride, identified in time. Inside the Workout are the following value objects:
   - **Start Time** consisting of a start datetime (the approximate class start time, used for ordering and trend data)
   - **FTW** reference ftw for the workout, is optional but cannot create zones without it.
   - **Summary (W1)** consisting of kcal, km, elapsed time. Summary is mandatory object.
   - **Averages (W2)** watt, rpm and km/h max and average. Averages are optional
   - **Zones (W3)** time and percent for five zones based on ftw. Zones are optional
   - **ClassInfo** (instructor, class type), optional and future
   - **BikeRef** (a bike id only), optional
**Bike is its own aggregate root.** The Workout refers to it by id through `BikeRef` and never contains it. A bike's definition is designed in its own sub-slice.
Identity. The workout id is a UUID created by the Workout itself when it is first created. A separate rebuild path takes an existing id when a workout is loaded from storage.
## Implementation Notes
The class diagram for the aggregate root and its value objects are:
```mermaid
classDiagram
    direction LR
    class Workout {
        <<Aggregate Root>>
        id: Guid 
   startTime: dateTime
  ftw: int
    }
    class Summary {
        <<Value Object>>
        kcal: float
        km: float
        elapsed time: duration
    }
    class Averages {
        <<Value Object>>
        watt max and avg: int
        rpm max and avg: int
        km/h max and avg: int
    }
    class Zones {
        <<Value Object>>
        time and percent for 5 zones: duration and int
    }
    class ClassInfo {
        <<Value Object>>
    }
    class BikeRef {
        <<Value Object>>
        bike id
    }
class Bike {
<<Aggregate Root>>
Id: Guid
}
    Workout *-- Summary
    Workout *-- "0..1" Averages
    Workout *-- "0..1" Zones
    Workout *-- "0..1" ClassInfo
    Workout *-- "0..1" BikeRef
    BikeRef ..> Bike : by id only
    note for Workout "Slice 1.1 builds: id and Summary only"
    note for Bike "Own aggregate, defined in its own sub-slice"
```
## Scope for slice 1.1
Only the Workout id and Summary are built. Averages and Zones arrive with persistence (Slice 2), Bike and BikeRef in the bike sub-slice, and ClassInfo later. The root's structure should allow the optional parts to be added without redesign.
## Open questions
1. **Identity:** is time ever part of the identity, or only an attribute? (The id itself is decided: a UUID created by the Workout.) What does a correction after saving do to identity?
2. **Which time is the workout's time:** decided as the approximate class start time. Still open: how the photo importer derives it (capture time minus elapsed time is only approximate) and whether Garmin data later refines it.
3. **Optional parts:** how does the root express absence, and how are rules that need two optional parts (for example Averages and Zones together) expressed?
## Consequences
**Positive**
- A bike's ratings can change without touching workout history.
- Cross-part rules live in one place.
- The domain is independent of the reader and its console-screen vocabulary.
**Negative or to manage**
- A `BikeRef` can point to a bike that no longer exists. A policy is needed (for example, bikes are never deleted, only retired).
- Questions that span aggregates, such as average watts per bike, can't be answered through the aggregates alone. They will need a read-side query that joins the two.
• The workout id is created by the Workout, so importing the same photo twice yields two ids. Duplicate detection must use something other than the id.
## Alternatives considered
- **Bike inside Workout:** rejected. It would duplicate bike data in every workout and blur the bike's own history.
- **Parts named after console screens (W1/W2/W3):** rejected. It ties the domain to the capture mechanism.
 