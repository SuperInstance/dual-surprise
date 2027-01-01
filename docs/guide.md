# dual-surprise guide

## Why one residual is not enough

A camera blackout and a slipped object can both raise one residual. They are not the same event. This crate names which store moved past a threshold: perception, prediction, or the mapping between the two stores.

`perception_delta` is how far the new perception sits from the stored one. `prediction_delta` is how far the new prediction sits from the stored one. `mapped_error` is how far the mapped perception sits from the prediction. A store "moved" when its value is strictly greater than `threshold`.

## Call

```rust
use dual_surprise::{classify, Surprise};

assert_eq!(classify(0.4, 0.01, 0.02, 0.1).unwrap(), Surprise::PerceptionNovel);
assert_eq!(classify(0.01, 0.5, 0.5, 0.1).unwrap(), Surprise::PredictionMiss);
assert_eq!(classify(0.4, 0.4, 0.4, 0.1).unwrap(), Surprise::MappingBreak);
```

## Success

| Result | When |
|---|---|
| `Quiet` | perception, prediction, and mapped error are all at or below the threshold |
| `PerceptionNovel` | perception moved, prediction stayed, mapping stayed intact |
| `PredictionMiss` | perception stayed, and prediction or mapped error moved |
| `MappingBreak` | perception moved, and prediction or mapped error also moved |

Perception moved and mapping intact is `PerceptionNovel`. A prediction miss is `PredictionMiss`. Both stores moved is `MappingBreak`.

## Failure

| `SurpriseError` | Meaning |
|---|---|
| `NonFinite` | any of the four inputs is NaN or infinite |
| `Negative` | `perception_delta`, `prediction_delta`, or `mapped_error` is below zero |
| `ThresholdNotPositive` | `threshold` is zero or negative |

Threshold 0 is refused. A negative delta is refused. A negative threshold is refused as `ThresholdNotPositive` after the finite and negative-delta checks.

## Invariants

- Comparison is strict: a value equal to the threshold has not moved.
- Finite checks run first, then negative deltas, then a non-positive threshold.
- The crate classifies caller-supplied numbers. It does not read a camera or a map.

## Out of scope

Perception, prediction, mapping arithmetic, residual computation, and deciding what to do after a named surprise.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. `PerceptionNovel` does not prove the world changed. `PredictionMiss` does not prove the predictor is broken. `MappingBreak` does not prove which store is wrong. `Quiet` does not prove the stores are correct.
