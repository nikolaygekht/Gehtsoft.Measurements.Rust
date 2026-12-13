//! Helpers shared by the integration tests.

/// `actual` is within `tolerance` of `expected` (AwesomeAssertions `BeApproximately`).
#[track_caller]
#[allow(dead_code)] // not every test file uses every helper
pub fn assert_approx(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}
