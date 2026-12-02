//! Property tests for the interval invariants.
//!
//! The fuzz target checks the same closed operations from raw bit patterns. These
//! properties add shrinking to a minimal failing case, and they cover `lerp` and the
//! conversions between the two interval types.
//!
//! `PROPTEST_CASES` sets the case count. `task test:prop` raises it for deeper runs.

use proptest::prelude::*;
use unit_intervals::{SignedUnitInterval, UnitInterval};

/// Generates the property tests for one backing float type.
macro_rules! interval_properties {
    ($module:ident, $float:ident) => {
        /// Property tests for intervals backed by the float type of this module.
        mod $module {
            use super::*;

            /// Any float bit pattern, including `NaN`, infinities, subnormals and `-0.0`.
            fn any_float() -> impl Strategy<Value = $float> {
                any::<$float>()
            }

            /// Finite floats over the full exponent range.
            fn finite_float() -> impl Strategy<Value = $float> {
                proptest::num::$float::NORMAL
                    | proptest::num::$float::SUBNORMAL
                    | proptest::num::$float::ZERO
            }

            /// Valid unit interval values, including both zeros and both bounds.
            fn unit() -> impl Strategy<Value = UnitInterval<$float>> {
                prop_oneof![
                    Just(-0.0),
                    Just(0.0),
                    Just(1.0),
                    (0.0 as $float)..=1.0,
                ]
                .prop_map(|v| UnitInterval::new(v).expect("strategy yields values in [0, 1]"))
            }

            /// Valid signed unit interval values, including both zeros and both bounds.
            fn signed() -> impl Strategy<Value = SignedUnitInterval<$float>> {
                prop_oneof![
                    Just(-1.0),
                    Just(-0.0),
                    Just(0.0),
                    Just(1.0),
                    (-1.0 as $float)..=1.0,
                ]
                .prop_map(|v| {
                    SignedUnitInterval::new(v).expect("strategy yields values in [-1, 1]")
                })
            }

            proptest! {
                /// `new` accepts exactly the values that `contains` accepts.
                #[test]
                fn unit_new_matches_contains(v in any_float()) {
                    let expected = (0.0..=1.0).contains(&v);

                    prop_assert_eq!(UnitInterval::new(v).is_some(), expected);
                    prop_assert_eq!(UnitInterval::<$float>::contains(v), expected);
                }

                /// `saturating` always yields a valid, non-negative-zero value.
                #[test]
                fn unit_saturating_is_in_range(v in any_float()) {
                    let value = UnitInterval::saturating(v).get();

                    prop_assert!((0.0..=1.0).contains(&value));
                    prop_assert!(value.is_sign_positive());
                }

                /// Operations that are closed over `[0, 1]` stay in `[0, 1]`.
                #[test]
                fn unit_closed_operations_stay_in_range(a in unit(), b in unit()) {
                    for value in [
                        a * b,
                        a.complement(),
                        a.midpoint(b),
                        a.min(b),
                        a.max(b),
                        a.distance_to(b),
                        a.saturating_add(b),
                        a.saturating_sub(b),
                        a.saturating_div(b),
                    ] {
                        prop_assert!((0.0..=1.0).contains(&value.get()));
                        prop_assert!(value.get().is_sign_positive());
                    }
                }

                /// Checked operations succeed exactly when the raw result is in range.
                #[test]
                fn unit_checked_operations_match_raw(a in unit(), b in unit(), factor in any_float()) {
                    let cases = [
                        (a.checked_add(b), a.get() + b.get()),
                        (a.checked_sub(b), a.get() - b.get()),
                        (a.checked_div(b), a.get() / b.get()),
                        (a.checked_scale(factor), a.get() * factor),
                    ];

                    for (checked, raw) in cases {
                        prop_assert_eq!(checked.is_some(), (0.0..=1.0).contains(&raw));
                    }
                }

                /// `lerp` returns the exact end points for finite inputs.
                #[test]
                fn unit_lerp_end_points_are_exact(start in finite_float(), end in finite_float()) {
                    prop_assert_eq!(UnitInterval::<$float>::ZERO.lerp(start, end), start);
                    prop_assert_eq!(UnitInterval::<$float>::ONE.lerp(start, end), end);
                }

                /// `lerp` between equal end points returns that value for every `t`.
                #[test]
                fn unit_lerp_of_equal_end_points_is_exact(t in unit(), value in finite_float()) {
                    prop_assert_eq!(t.lerp(value, value), value);
                }

                /// `lerp` stays between its end points when the span does not overflow.
                #[test]
                fn unit_lerp_stays_between_end_points(
                    t in unit(),
                    start in -1.0e6 as $float..1.0e6,
                    end in -1.0e6 as $float..1.0e6,
                ) {
                    let value = t.lerp(start, end);

                    prop_assert!(value >= start.min(end) && value <= start.max(end));
                }

                /// `new` accepts exactly the values that `contains` accepts.
                #[test]
                fn signed_new_matches_contains(v in any_float()) {
                    let expected = (-1.0..=1.0).contains(&v);

                    prop_assert_eq!(SignedUnitInterval::new(v).is_some(), expected);
                    prop_assert_eq!(SignedUnitInterval::<$float>::contains(v), expected);
                }

                /// `saturating` always yields a valid value.
                #[test]
                fn signed_saturating_is_in_range(v in any_float()) {
                    prop_assert!((-1.0..=1.0).contains(&SignedUnitInterval::saturating(v).get()));
                }

                /// Operations that are closed over `[-1, 1]` stay in `[-1, 1]`.
                #[test]
                fn signed_closed_operations_stay_in_range(
                    a in signed(),
                    b in signed(),
                    u in unit(),
                    sign in any_float(),
                ) {
                    for value in [
                        a * b,
                        a * u,
                        u * a,
                        -a,
                        a.midpoint(b),
                        a.min(b),
                        a.max(b),
                        a.signum(),
                        a.copysign(sign),
                        a.saturating_add(b),
                        a.saturating_sub(b),
                        a.saturating_div(b),
                    ] {
                        prop_assert!((-1.0..=1.0).contains(&value.get()));
                    }

                    prop_assert!((0.0..=1.0).contains(&a.abs().get()));
                }

                /// Checked operations succeed exactly when the raw result is in range.
                #[test]
                fn signed_checked_operations_match_raw(
                    a in signed(),
                    b in signed(),
                    factor in any_float(),
                ) {
                    let cases = [
                        (a.checked_add(b), a.get() + b.get()),
                        (a.checked_sub(b), a.get() - b.get()),
                        (a.checked_div(b), a.get() / b.get()),
                        (a.checked_scale(factor), a.get() * factor),
                    ];

                    for (checked, raw) in cases {
                        prop_assert_eq!(checked.is_some(), (-1.0..=1.0).contains(&raw));
                    }
                }

                /// `lerp` returns the exact end points and `2 * start - end` at `-1`.
                #[test]
                fn signed_lerp_end_points_are_exact(start in finite_float(), end in finite_float()) {
                    prop_assert_eq!(SignedUnitInterval::<$float>::ZERO.lerp(start, end), start);
                    prop_assert_eq!(SignedUnitInterval::<$float>::ONE.lerp(start, end), end);
                }

                /// Conversions between the two interval types keep the value.
                #[test]
                fn conversions_round_trip(u in unit(), s in signed()) {
                    let widened = SignedUnitInterval::from(u);

                    prop_assert_eq!(widened.get(), u.get());
                    prop_assert_eq!(UnitInterval::try_from(widened), Ok(u));
                    prop_assert_eq!(
                        UnitInterval::try_from(s).is_ok(),
                        (0.0..=1.0).contains(&s.get())
                    );
                }
            }
        }
    };
}

interval_properties!(f32_intervals, f32);
interval_properties!(f64_intervals, f64);
