# Slice 03: Image reading (CLI)

**Goal:** Given a console photo, produce structured readings with a confidence signal, measured against ground truth, entirely on-device.
**Depends on:** 01
**Risk:** High. This is the hardest slice; it is split into phases so each has its own go/no-go.

## Phase 3a: Ground truth and harness
- Label about 30 sessions by hand from your archive. Label from the same copies the reader will see: Messenger copies are usually recompressed and downscaled, which affects readability.
- Add a quick glare grade per photo while labelling (clean / moderate / severe). You are not sure how bad the glare is; this tells you how hard the problem really is, and lets the harness report accuracy per grade. Keep a few severe cases in the held-out set.
- Define a simple label format (one file per photo or one CSV) and a loader.
- Build the evaluation harness *before* any reader: field-level accuracy, whole-session pass rate, and checksum pass rate.

## Phase 3b: Screen identification and normalisation
- Decide how a photo is classified as W1, W2 or W3 (layout cues, header text, structure).
- Locate the screen and correct perspective. Decide how much you need to handle glare (brightness normalisation, local contrast, multiple candidate crops).

## Phase 3c: Baseline reader
- Fixed-layout region extraction, then recognition of a small glyph set (digits, colon, point) from a dot-matrix font.
- Start with the simplest approach that could work (e.g. template matching against glyph samples). Measure it.

## Phase 3d: Learned reader (optional comparison)
- Small classifier for glyph cells or fields, trained outside Rust if you like, run in Rust via an ONNX-capable runtime or a Rust ML framework.
- Compare against 3c using the harness. Record the result in ADR 0004.

## Phase 3e: Confidence and cross-validation
- Combine per-field confidence with the data rules (zone times sum to elapsed time, etc.) to flag reads that need human review.

## Design questions to answer
- Is the problem really OCR, or classification of a known glyph grid? How does that change the approach?
- What is the cheapest preprocessing that defeats glare, and where does it stop working?
- Which Rust image and inference options are viable on Android later (pure Rust versus bindings to native libraries)? Keep the reader behind a port so you can swap it.
- What accuracy is "good enough" when a human edit step follows? Decide the threshold up front.
- How do you avoid overfitting to the photos you looked at while designing the reader (held-out set)?

## Definition of done
Standard DoD, plus: a CLI command reads a photo and prints readings with confidence; the harness reports accuracy on a held-out set; ADR 0004 records which approach won and why; low-confidence photos are flagged rather than silently wrong.

## Stretch goals
- Guided-capture hints that would help the reader (informs slice 09).
- Automatic suggestion of which field is most likely wrong.
- Benchmark inference time on a Pixel 6-class device (later).

## Suggested issues
- Label format and loader
- Evaluation harness
- Screen classifier
- Perspective correction
- Glare mitigation experiments
- Glyph recognition baseline
- Learned reader comparison (spike)
- Confidence scoring

## Learning focus
Image processing in Rust, experiment discipline (measure before optimising), ports for swappable implementations.
