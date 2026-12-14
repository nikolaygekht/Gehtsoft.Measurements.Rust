//! serde (feature `serde`): port of the C# `JsonConverterTest` (the compact converter is the
//! only written form; the default C# object form `{"value":"…"}` is read), the unit enums,
//! and the JSON round trip of every kind.

#![cfg(feature = "serde")]

mod common;

use std::collections::BTreeMap;

use gehtsoft_measurements::{
    AngularUnit, DistanceUnit, Measurement, TimeUnit, Unit, WeightUnit, define_units,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

type Distance = Measurement<DistanceUnit>;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Shot {
    range: Measurement<DistanceUnit>,
    bullet: Measurement<WeightUnit>,
}

#[track_caller]
fn assert_same<U: Unit>(actual: Measurement<U>, expected: Measurement<U>) {
    assert_eq!(
        (actual.value().to_bits(), actual.unit()),
        (expected.value().to_bits(), expected.unit()),
        "{actual:?} vs {expected:?}"
    );
}

/// C# `WritesABareString`.
#[test]
fn writes_a_bare_string() {
    let value = Distance::new(10.5, DistanceUnit::Inch);
    assert_eq!(serde_json::to_string(&value).unwrap(), "\"10.5in\"");
}

/// C# `ReadsABareString`.
#[test]
fn reads_a_bare_string() {
    let value: Distance = serde_json::from_str("\"10.5in\"").unwrap();
    assert_same(value, Distance::new(10.5, DistanceUnit::Inch));
}

/// C# `RoundTripsBothMeasurementTypes` (`DecimalMeasurement` is not ported: both are `f64`).
#[test]
fn round_trips_in_a_struct() {
    let shot = Shot {
        range: DistanceUnit::Yard.new(300.0),
        bullet: WeightUnit::Grain.new(168.0),
    };
    let json = serde_json::to_string(&shot).unwrap();
    assert_eq!(json, r#"{"Range":"300yd","Bullet":"168gr"}"#);
    let restored: Shot = serde_json::from_str(&json).unwrap();
    assert_same(restored.range, shot.range);
    assert_same(restored.bullet, shot.bullet);
}

/// C# `WorksForCollections`.
#[test]
fn works_for_collections() {
    let values = vec![DistanceUnit::Foot.new(1.0), DistanceUnit::Inch.new(6.0)];
    let json = serde_json::to_string(&values).unwrap();
    assert_eq!(json, r#"["1ft","6in"]"#);
    let restored: Vec<Distance> = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.len(), 2);
    assert_same(restored[0], values[0]);
    assert_same(restored[1], values[1]);
}

/// C# `WorksAsADictionaryValue`.
#[test]
fn works_as_a_dictionary_value() {
    let map = BTreeMap::from([("range".to_owned(), DistanceUnit::Yard.new(100.0))]);
    let json = serde_json::to_string(&map).unwrap();
    assert_eq!(json, r#"{"range":"100yd"}"#);
    let restored: BTreeMap<String, Distance> = serde_json::from_str(&json).unwrap();
    assert_same(restored["range"], map["range"]);
}

/// C# `TheDefaultShapeIsUntouched`: the object form C# writes without the converter is read.
#[test]
fn reads_the_default_csharp_object_form() {
    let expected = Distance::new(10.5, DistanceUnit::Inch);
    let value: Distance = serde_json::from_str(r#"{"value":"10.5in"}"#).unwrap();
    assert_same(value, expected);
    // other properties are ignored, as System.Text.Json does by default
    let value: Distance = serde_json::from_str(r#"{"other":[1,2],"value":"10.5in"}"#).unwrap();
    assert_same(value, expected);
}

/// C# `InvalidJsonIsRejected`, plus the object form's failures.
#[test]
fn invalid_json_is_rejected() {
    for json in [
        "\"nonsense\"",
        "\"10.5unknown\"",
        "12",
        "null",
        "{}",
        "true",
        "[\"1m\"]",
        r#"{"value":12}"#,
        r#"{"value":"1m","value":"2m"}"#,
        r#"{"value":"12"}"#,
    ] {
        assert!(
            serde_json::from_str::<Distance>(json).is_err(),
            "{json} was accepted"
        );
    }
    let error = serde_json::from_str::<Distance>("\"10.5unknown\"").unwrap_err();
    assert!(error.to_string().contains("10.5unknown"), "{error}");
    let error = serde_json::from_str::<Distance>("{}").unwrap_err();
    assert!(
        error.to_string().contains("missing field `value`"),
        "{error}"
    );
}

/// `Option<Measurement>` reads `null` as `None` (the measurement itself does not).
#[test]
fn an_optional_measurement_accepts_null() {
    let value: Option<Distance> = serde_json::from_str("null").unwrap();
    assert!(value.is_none());
    let value: Option<Distance> = serde_json::from_str("\"1m\"").unwrap();
    assert_same(value.unwrap(), DistanceUnit::Meter.new(1.0));
}

/// C# `HugeValueRoundTrips`, and the other extreme values.
#[test]
fn extreme_values_round_trip() {
    for value in [
        f64::MAX,
        f64::MIN,
        f64::MIN_POSITIVE,
        5e-324,
        -0.0,
        1e-5,
        1e17,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let m = Distance::new(value, DistanceUnit::Inch);
        let json = serde_json::to_string(&m).unwrap();
        assert_same(serde_json::from_str(&json).unwrap(), m);
    }
    let nan = Distance::new(f64::NAN, DistanceUnit::Inch);
    let json = serde_json::to_string(&nan).unwrap();
    assert_eq!(json, "\"NaNin\"");
    let back: Distance = serde_json::from_str(&json).unwrap();
    assert!(back.value().is_nan());
}

#[test]
fn units_are_their_names() {
    assert_eq!(
        serde_json::to_string(&DistanceUnit::Yard).unwrap(),
        "\"yd\""
    );
    assert_eq!(serde_json::to_string(&AngularUnit::MOA).unwrap(), "\"moa\"");
    assert_eq!(
        serde_json::to_string(&TimeUnit::Microsecond).unwrap(),
        "\"µs\""
    );
    // the alternative name is read too
    assert_eq!(
        serde_json::from_str::<DistanceUnit>(r#""\"""#).unwrap(),
        DistanceUnit::Inch
    );
    assert_eq!(
        serde_json::from_str::<TimeUnit>("\"us\"").unwrap(),
        TimeUnit::Microsecond
    );
    for json in ["\"YD\"", "\"\"", "1", "null", "{}"] {
        assert!(
            serde_json::from_str::<DistanceUnit>(json).is_err(),
            "{json} was accepted"
        );
    }
    let error = serde_json::from_str::<DistanceUnit>("\"furlong\"").unwrap_err();
    assert!(error.to_string().contains("furlong"), "{error}");
}

define_units! {
    /// A consumer-defined kind.
    pub enum RulerUnit {
        /// Inch.
        Inch: "in" | "\"", 1 => Base;
        /// Centimeter.
        Centimeter: "cm", 1 => Divide(2.54);
    }
}

#[derive(Serialize, Deserialize)]
struct Ruler {
    #[serde(with = "gehtsoft_measurements::serde_unit")]
    unit: RulerUnit,
    length: Measurement<RulerUnit>,
}

#[test]
fn consumer_units_work_through_serde_unit() {
    let ruler = Ruler {
        unit: RulerUnit::Centimeter,
        length: RulerUnit::Inch.new(12.0),
    };
    let json = serde_json::to_string(&ruler).unwrap();
    assert_eq!(json, r#"{"unit":"cm","length":"12in"}"#);
    let back: Ruler = serde_json::from_str(&json).unwrap();
    assert_eq!(back.unit, RulerUnit::Centimeter);
    assert_same(back.length, ruler.length);
}

/// Every unit of the kind and a set of values survive JSON bit for bit, unit included; every
/// unit survives as a unit value too.
fn json_round_trips<U: Unit + Serialize + DeserializeOwned>() {
    let values = [
        0.0,
        1.0,
        -1.5,
        0.1,
        1.0 / 3.0,
        123_456_789.123,
        6.02e23,
        1e-9,
    ];
    for info in U::units() {
        let json = serde_json::to_string(&info.unit).unwrap();
        assert_eq!(json, format!("\"{}\"", info.name.replace('"', "\\\"")));
        assert_eq!(serde_json::from_str::<U>(&json).unwrap(), info.unit);
        for value in values {
            let m = Measurement::new(value, info.unit);
            let json = serde_json::to_string(&m).unwrap();
            let back: Measurement<U> = serde_json::from_str(&json)
                .unwrap_or_else(|e| panic!("{json} does not read back: {e}"));
            assert_same(back, m);
            let object = format!("{{\"value\":{json}}}");
            assert_same(serde_json::from_str(&object).unwrap(), m);
        }
    }
}

#[test]
fn every_kind_round_trips() {
    common::for_every_kind!(json_round_trips());
}
