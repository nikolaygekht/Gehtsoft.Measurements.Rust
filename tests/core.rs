//! Port of the C# `CoreClassesTest` (the parts that do not need parsing, formatting or
//! serialization, which come in later phases), using the C# test-only `TestUnit` declared from
//! outside the crate — which also checks that `define_units!` works for consumers.

// the test data is copied verbatim from the C# tests, approximations of π included
#![allow(clippy::approx_constant)]

mod common;

use common::assert_approx;
use gehtsoft_measurements::{AngularUnit, DistanceUnit, Error, Measurement, Unit, define_units};
use std::cmp::Ordering;

// C# TestConversion / TestConversion2 (double part)
fn custom_to_base(value: f64) -> f64 {
    (2.0 / value) - 1.0
}

fn custom_from_base(value: f64) -> f64 {
    2.0 / (value + 1.0)
}

define_units! {
    /// C# `Gehtsoft.Measurements.Test.TestUnit`: one unit per conversion operation.
    pub enum TestUnit {
        Unit1: "\"" | "u1", 3 => Add(2.0);
        Unit2: "u2", 2 => Subtract(2.0);
        Unit3: "u3", 2 => SubtractFromFactor(2.0);
        Unit4: "u4", 2 => Multiply(2.0);
        Unit5: "u5", 2 => Divide(2.0);
        Unit6: "u6", 2 => DivideFactor(2.0);
        Unit7: "u7", 2 => Multiply(2.0), Add(4.0);
        Unit8: "u8", 2 => Custom(custom_to_base, custom_from_base);
        Unit9: "u9", 2 => Custom(custom_to_base, custom_from_base);
        Unit10: "u10", 2 => Tan;
        Unit11: "u11", 2 => Atan;
        Unit12: "u12", 2 => Negate;
        Base: "n1" | "n2", 5 => Base;
    }
}

type M = Measurement<TestUnit>;

#[test]
fn list() {
    assert_eq!(M::base_unit(), TestUnit::Base);
    assert_eq!(TestUnit::BASE, TestUnit::Base);

    let names: Vec<_> = M::unit_names().collect();
    assert_eq!(names.len(), 13);
    for expected in [
        (TestUnit::Base, "n1"),
        (TestUnit::Unit1, "\""),
        (TestUnit::Unit2, "u2"),
        (TestUnit::Unit3, "u3"),
        (TestUnit::Unit4, "u4"),
        (TestUnit::Unit5, "u5"),
        (TestUnit::Unit6, "u6"),
        (TestUnit::Unit7, "u7"),
        (TestUnit::Unit8, "u8"),
        (TestUnit::Unit9, "u9"),
        (TestUnit::Unit10, "u10"),
        (TestUnit::Unit11, "u11"),
        (TestUnit::Unit12, "u12"),
    ] {
        assert!(names.contains(&expected), "{expected:?} is missing");
    }
}

#[test]
fn parse_unit_name() {
    assert_eq!(M::parse_unit_name("n1"), Ok(TestUnit::Base));
    assert_eq!(M::parse_unit_name("n2"), Ok(TestUnit::Base));
    assert_eq!(M::parse_unit_name("u1"), Ok(TestUnit::Unit1));
    assert_eq!(M::parse_unit_name("\""), Ok(TestUnit::Unit1));
    assert_eq!(M::parse_unit_name("u2"), Ok(TestUnit::Unit2));
    assert_eq!(
        M::parse_unit_name("unknown"),
        Err(Error::UnknownUnit("unknown".to_owned()))
    );
}

#[test]
fn get_name() {
    assert_eq!(M::unit_name(TestUnit::Base), "n1");
    assert_eq!(M::unit_name(TestUnit::Unit1), "\"");
    assert_eq!(M::unit_name(TestUnit::Unit2), "u2");
    assert_eq!(M::unit_name(TestUnit::Unit7), "u7");
    assert_eq!(TestUnit::Unit1.alternative_name(), Some("u1"));
    assert_eq!(TestUnit::Unit2.alternative_name(), None);
}

#[test]
fn default_accuracy() {
    assert_eq!(M::unit_default_accuracy(TestUnit::Base), 5);
    assert_eq!(M::unit_default_accuracy(TestUnit::Unit1), 3);
    assert_eq!(M::unit_default_accuracy(TestUnit::Unit2), 2);
}

#[test]
fn conversion_method1() {
    let cases = [
        (10.0, TestUnit::Base, 10.0),
        (10.0, TestUnit::Unit1, 12.0),
        (10.0, TestUnit::Unit2, 8.0),
        (10.0, TestUnit::Unit3, -8.0),
        (10.0, TestUnit::Unit4, 20.0),
        (10.0, TestUnit::Unit5, 5.0),
        (10.0, TestUnit::Unit6, 0.2),
        (10.0, TestUnit::Unit7, 24.0),
        (10.0, TestUnit::Unit8, -0.8),
        (10.0, TestUnit::Unit9, -0.8),
        (0.392699081698724, TestUnit::Unit10, 0.414213562373),
        (0.414213562373, TestUnit::Unit11, 0.392699081698724),
        (1.0, TestUnit::Unit12, -1.0),
    ];
    for (value, unit, expected) in cases {
        assert_approx(M::to_base(value, unit), expected, 1e-10);
        assert_approx(M::from_base(expected, unit), value, 1e-10);

        let v1 = M::new(value, unit);
        assert_approx(v1.value_in(TestUnit::Base), expected, 1e-10);
        assert_approx(v1.to(TestUnit::Base).value(), expected, 1e-10);
    }
}

#[test]
fn conversion_method2() {
    let cases = [
        (8.0, TestUnit::Unit2, -4.0, TestUnit::Unit3),
        (20.0, TestUnit::Unit4, 38.0, TestUnit::Unit1),
        (10.0, TestUnit::Unit8, 10.0, TestUnit::Unit9),
        (10.0, TestUnit::Unit9, 10.0, TestUnit::Unit8),
    ];
    for (value, unit, expected, unit1) in cases {
        assert_approx(M::convert(value, unit, unit1), expected, 1e-10);
    }
}

#[test]
fn compare() {
    let cases = [
        (1.0, TestUnit::Unit1, 1.0, TestUnit::Unit1, Ordering::Equal),
        (
            2.0,
            TestUnit::Unit1,
            1.0,
            TestUnit::Unit1,
            Ordering::Greater,
        ),
        (1.0, TestUnit::Unit1, 2.0, TestUnit::Unit1, Ordering::Less),
        (12.0, TestUnit::Unit2, 5.0, TestUnit::Unit4, Ordering::Equal),
        (
            13.0,
            TestUnit::Unit2,
            5.0,
            TestUnit::Unit4,
            Ordering::Greater,
        ),
        (12.0, TestUnit::Unit2, 6.0, TestUnit::Unit4, Ordering::Less),
        (
            1e-13,
            TestUnit::Base,
            1e-13,
            TestUnit::Base,
            Ordering::Equal,
        ),
        (
            2e-13,
            TestUnit::Base,
            1e-13,
            TestUnit::Base,
            Ordering::Greater,
        ),
        (1e-13, TestUnit::Base, 2e-13, TestUnit::Base, Ordering::Less),
    ];
    for (value1, unit1, value2, unit2, expected) in cases {
        let v1 = M::new(value1, unit1);
        let v2 = M::new(value2, unit2);
        assert_eq!(v1.partial_cmp(&v2), Some(expected), "{v1:?} vs {v2:?}");
        match expected {
            Ordering::Equal => {
                assert!(v1 == v2 && v1 >= v2 && v1 <= v2);
                assert!(!(v1 != v2 || v1 > v2 || v1 < v2));
            }
            Ordering::Greater => {
                assert!(v1 != v2 && v1 > v2 && v1 >= v2);
                assert!(!(v1 < v2 || v1 <= v2));
            }
            Ordering::Less => {
                assert!(v1 != v2 && v1 < v2 && v1 <= v2);
                assert!(!(v1 > v2 || v1 >= v2));
            }
        }
    }
}

#[test]
fn new_unit_extension() {
    let u1 = AngularUnit::MOA.new(25.0);
    assert!(u1 == Measurement::new(25.0, AngularUnit::MOA));

    let u2 = DistanceUnit::Point.new(1.23456);
    assert_eq!(u2.value(), 1.23456);
    assert_eq!(u2.unit(), DistanceUnit::Point);

    // the trait method, for generic code
    fn make<U: Unit>(unit: U) -> Measurement<U> {
        Unit::new(unit, 2.0)
    }
    assert_eq!(make(DistanceUnit::Foot).value(), 2.0);
}

#[test]
fn tuple() {
    let u1 = Measurement::from((15.0, AngularUnit::MOA));
    assert!(u1 == AngularUnit::MOA.new(15.0));
    assert_eq!(u1.unit(), AngularUnit::MOA);

    let t: (f64, AngularUnit) = u1.into();
    assert_eq!(t, (15.0, AngularUnit::MOA));
}

// The equality halves of the C# hash tests; the measurement is not `Hash` in Rust.
#[test]
fn equality_is_tolerance_based() {
    let a = DistanceUnit::Inch.new(1000.0);
    let b = DistanceUnit::Inch.new(1000.0 + 1e-10);
    assert!(a == b);

    let yard = DistanceUnit::Yard.new(1.0);
    let inch = DistanceUnit::Inch.new(36.0);
    assert!(yard == inch);

    let c = DistanceUnit::Inch.new(1001.0);
    assert!(a != c);

    for i in 1..=500 {
        let original = DistanceUnit::Meter.new(f64::from(i) * 0.5);
        let round_tripped = original.to(DistanceUnit::Foot).to(DistanceUnit::Meter);
        assert!(round_tripped == original);
        assert!(original.to(DistanceUnit::Foot) == original);
        if i > 1 {
            assert!(DistanceUnit::Meter.new(f64::from(i - 1) * 0.5) != original);
        }
    }
}

#[test]
fn nan_and_infinity_compare_as_f64() {
    // Rust f64 semantics, not the C# ones (decided 2026-12-13): C# orders NaN below
    // everything and, through the tolerance, makes an infinity equal to every number.
    let nan = M::new(f64::NAN, TestUnit::Base);
    let inf = M::new(f64::INFINITY, TestUnit::Base);
    let neg_inf = M::new(f64::NEG_INFINITY, TestUnit::Base);
    let big = M::new(1e308, TestUnit::Base);

    assert!(nan != nan);
    assert_eq!(nan.partial_cmp(&neg_inf), None);
    assert_eq!(neg_inf.partial_cmp(&nan), None);
    assert!(nan != neg_inf);

    assert!(inf == inf);
    assert!(neg_inf == neg_inf);
    assert!(inf != M::new(0.0, TestUnit::Base));
    assert!(inf > big && big < inf);
    assert!(neg_inf < -big);
    assert!(inf != neg_inf && neg_inf < inf);
}

#[test]
fn zero() {
    let z = Measurement::<DistanceUnit>::zero();
    assert_eq!(z.value(), 0.0);
    assert_eq!(z.unit(), DistanceUnit::Inch);
}

#[test]
fn operators() {
    let yd = DistanceUnit::Yard.new(1.0);
    let ft = DistanceUnit::Foot.new(1.5);

    let sum = yd + ft;
    assert_eq!((sum.value(), sum.unit()), (1.5, DistanceUnit::Yard));
    let diff = ft - yd;
    assert_eq!((diff.value(), diff.unit()), (-1.5, DistanceUnit::Foot));
    assert_eq!((yd * 3.0).value(), 3.0);
    assert_eq!((3.0 * yd).value(), 3.0);
    assert_eq!((yd / 4.0).value(), 0.25);
    assert_eq!(ft / yd, 0.5);
    let neg = -ft;
    assert_eq!((neg.value(), neg.unit()), (-1.5, DistanceUnit::Foot));

    let mut m = yd;
    m += ft;
    m -= DistanceUnit::Inch.new(18.0);
    m *= 4.0;
    m /= 2.0;
    assert_eq!((m.value(), m.unit()), (2.0, DistanceUnit::Yard));
}
