# dual-surprise

Name whether surprise came from perception, from prediction, or from the mapping between two stores.

A camera blackout and a slipped object can both raise one residual. They are not the same event. This crate keeps those cases apart.

```rust
use dual_surprise::{classify, Surprise};

assert_eq!(classify(0.4, 0.01, 0.02, 0.1).unwrap(), Surprise::PerceptionNovel);
assert_eq!(classify(0.01, 0.5, 0.5, 0.1).unwrap(), Surprise::PredictionMiss);
assert_eq!(classify(0.4, 0.4, 0.4, 0.1).unwrap(), Surprise::MappingBreak);
```
