# dual-surprise agent contract

## Call

- `classify(perception_delta, prediction_delta, mapped_error, threshold) -> Result<Surprise, SurpriseError>`
- `Surprise`: `Quiet`, `PerceptionNovel`, `PredictionMiss`, `MappingBreak`
- `SurpriseError`: `Negative`, `NonFinite`, `ThresholdNotPositive`

## Success

A store moved when its value is strictly greater than `threshold`.

- Perception moved, prediction intact, mapping intact: `PerceptionNovel`.
- Perception intact, prediction or mapped error moved: `PredictionMiss`.
- Both stores moved, or perception moved and mapping broke: `MappingBreak`.
- Nothing moved: `Quiet`.

## Failure

- Threshold `0`: `ThresholdNotPositive`.
- Negative `perception_delta`, `prediction_delta`, or `mapped_error`: `Negative`.
- Negative threshold: `ThresholdNotPositive`.
- NaN or infinite input: `NonFinite`.

## Invariants

- Finite check first, then negative deltas, then threshold `<= 0`.
- Equality with the threshold is not movement.
- The four inputs are caller-supplied distances. The crate does not compute them.

## Out of scope

Reading sensors, updating stores, computing residuals, and acting on the named surprise.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. A named surprise does not prove which physical event occurred. `Quiet` does not prove the mapping is correct.
