//! Name which store produced the surprise.
//!
//! A single residual cannot say whether the world changed, the prediction
//! missed, or the mapping between the two stores broke.

/// Which store moved past the named threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surprise {
    Quiet,
    /// Perception moved. The prediction store still matches the old map.
    PerceptionNovel,
    /// The prediction missed what the mapping expected.
    PredictionMiss,
    /// Both stores moved, and the mapping no longer joins them.
    MappingBreak,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurpriseError {
    Negative,
    NonFinite,
    ThresholdNotPositive,
}

/// Classify one step.
///
/// `perception_delta` is how far the new perception sits from the stored one.
/// `prediction_delta` is how far the new prediction sits from the stored one.
/// `mapped_error` is how far the mapped perception sits from the prediction.
pub fn classify(
    perception_delta: f64,
    prediction_delta: f64,
    mapped_error: f64,
    threshold: f64,
) -> Result<Surprise, SurpriseError> {
    if ![perception_delta, prediction_delta, mapped_error, threshold]
        .iter()
        .all(|value| value.is_finite())
    {
        return Err(SurpriseError::NonFinite);
    }
    if perception_delta < 0.0 || prediction_delta < 0.0 || mapped_error < 0.0 {
        return Err(SurpriseError::Negative);
    }
    if threshold <= 0.0 {
        return Err(SurpriseError::ThresholdNotPositive);
    }
    let perception_moved = perception_delta > threshold;
    let prediction_moved = prediction_delta > threshold;
    let mapping_broke = mapped_error > threshold;
    Ok(match (perception_moved, prediction_moved, mapping_broke) {
        (false, false, false) => Surprise::Quiet,
        (true, false, false) => Surprise::PerceptionNovel,
        (false, true, _) | (false, false, true) => Surprise::PredictionMiss,
        (true, true, _) | (true, false, true) => Surprise::MappingBreak,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_deltas_are_quiet() {
        assert_eq!(classify(0.01, 0.01, 0.01, 0.1).unwrap(), Surprise::Quiet);
    }

    #[test]
    fn perception_change_with_intact_mapping_is_novel_perception() {
        assert_eq!(
            classify(0.4, 0.01, 0.02, 0.1).unwrap(),
            Surprise::PerceptionNovel
        );
    }

    #[test]
    fn prediction_miss_is_named_separately() {
        assert_eq!(
            classify(0.01, 0.5, 0.5, 0.1).unwrap(),
            Surprise::PredictionMiss
        );
    }

    #[test]
    fn both_stores_moving_is_a_mapping_break() {
        assert_eq!(
            classify(0.4, 0.4, 0.4, 0.1).unwrap(),
            Surprise::MappingBreak
        );
    }

    #[test]
    fn negative_delta_is_refused() {
        assert_eq!(classify(-0.1, 0.0, 0.0, 0.1), Err(SurpriseError::Negative));
    }
}
