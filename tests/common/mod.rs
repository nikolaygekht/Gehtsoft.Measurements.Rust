//! Helpers shared by the integration tests.

/// `actual` is within `tolerance` of `expected` (AwesomeAssertions `BeApproximately`).
#[track_caller]
pub fn assert_approx(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}
