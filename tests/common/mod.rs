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

/// Calls the generic function `$f::<U>(args)` for every unit kind of the crate. Add a new kind
/// here and every generic test covers it.
#[allow(unused_macros)]
macro_rules! for_every_kind {
    ($f:ident ( $($arg:expr),* )) => {{
        $f::<gehtsoft_measurements::AccelerationUnit>($($arg),*);
        $f::<gehtsoft_measurements::AngularUnit>($($arg),*);
        $f::<gehtsoft_measurements::AreaUnit>($($arg),*);
        $f::<gehtsoft_measurements::AreaDensityUnit>($($arg),*);
        $f::<gehtsoft_measurements::DensityUnit>($($arg),*);
        $f::<gehtsoft_measurements::DistanceUnit>($($arg),*);
        $f::<gehtsoft_measurements::EnergyUnit>($($arg),*);
        $f::<gehtsoft_measurements::ForceUnit>($($arg),*);
        $f::<gehtsoft_measurements::GasConsumptionUnit>($($arg),*);
        $f::<gehtsoft_measurements::MomentumUnit>($($arg),*);
        $f::<gehtsoft_measurements::PowerUnit>($($arg),*);
        $f::<gehtsoft_measurements::PressureUnit>($($arg),*);
        $f::<gehtsoft_measurements::RotationalSpeedUnit>($($arg),*);
        $f::<gehtsoft_measurements::SolidAngularUnit>($($arg),*);
        $f::<gehtsoft_measurements::TemperatureUnit>($($arg),*);
        $f::<gehtsoft_measurements::TimeUnit>($($arg),*);
        $f::<gehtsoft_measurements::TorqueUnit>($($arg),*);
        $f::<gehtsoft_measurements::VelocityUnit>($($arg),*);
        $f::<gehtsoft_measurements::VolumeUnit>($($arg),*);
        $f::<gehtsoft_measurements::WeightUnit>($($arg),*);
    }};
}
#[allow(unused_imports)]
pub(crate) use for_every_kind;
