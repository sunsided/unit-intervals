//! Kani proof harnesses for the interval invariants.
//!
//! Each harness proves a property for every bit pattern of the inputs, not only for
//! sampled values. Run them with `task kani`. The harnesses compile only under
//! `cfg(kani)`, so normal builds do not see them.
//!
//! The harnesses use `f32`. CBMC models floats bit-precisely, and the `f64` proofs of the
//! same properties need much more time and memory. The property tests and the fuzz target
//! cover `f64`.

use crate::{SignedUnitInterval, UnitInterval};

/// Returns an arbitrary valid [`UnitInterval`], `-0.0` input included.
fn any_unit() -> UnitInterval<f32> {
    let value: f32 = kani::any();
    kani::assume(UnitInterval::<f32>::contains(value));

    UnitInterval::new(value).expect("value is in [0, 1]: assumed above")
}

/// Returns an arbitrary valid [`SignedUnitInterval`].
fn any_signed() -> SignedUnitInterval<f32> {
    let value: f32 = kani::any();
    kani::assume(SignedUnitInterval::<f32>::contains(value));

    SignedUnitInterval::new(value).expect("value is in [-1, 1]: assumed above")
}

/// Returns an arbitrary finite `f32`.
fn any_finite() -> f32 {
    let value: f32 = kani::any();
    kani::assume(value.is_finite());

    value
}

/// Checks that `value` is a valid unit interval value with a positive zero.
fn assert_unit(value: UnitInterval<f32>) {
    let inner = value.get();

    assert!((0.0..=1.0).contains(&inner));
    assert!(inner.is_sign_positive());
}

/// Checks that `value` is a valid signed unit interval value.
fn assert_signed(value: SignedUnitInterval<f32>) {
    assert!((-1.0..=1.0).contains(&value.get()));
}

/// `UnitInterval::new` accepts exactly `[0, 1]` and stores zero as `+0.0`.
#[kani::proof]
fn unit_new_accepts_exactly_the_interval() {
    let value: f32 = kani::any();

    match UnitInterval::new(value) {
        Some(unit) => assert_unit(unit),
        None => assert!(!(0.0..=1.0).contains(&value)),
    }
}

/// `UnitInterval::saturating` yields a valid value for every input, `NaN` included.
#[kani::proof]
fn unit_saturating_is_in_range() {
    assert_unit(UnitInterval::saturating(kani::any::<f32>()));
}

/// The product of two unit interval values stays in `[0, 1]`.
#[kani::proof]
fn unit_mul_is_closed() {
    assert_unit(any_unit() * any_unit());
}

/// `complement` stays in `[0, 1]`.
#[kani::proof]
fn unit_complement_is_closed() {
    assert_unit(any_unit().complement());
}

/// `midpoint` stays in `[0, 1]`.
#[kani::proof]
fn unit_midpoint_is_closed() {
    assert_unit(any_unit().midpoint(any_unit()));
}

/// `distance_to` stays in `[0, 1]`.
#[kani::proof]
fn unit_distance_is_closed() {
    assert_unit(any_unit().distance_to(any_unit()));
}

/// `saturating_div` stays in `[0, 1]`, also for division by zero.
#[kani::proof]
fn unit_saturating_div_is_in_range() {
    assert_unit(any_unit().saturating_div(any_unit()));
}

/// `lerp` returns the exact end points for finite inputs.
#[kani::proof]
fn unit_lerp_end_points_are_exact() {
    let start = any_finite();
    let end = any_finite();

    assert!(UnitInterval::<f32>::ZERO.lerp(start, end) == start);
    assert!(UnitInterval::<f32>::ONE.lerp(start, end) == end);
}

/// `lerp` between equal finite end points returns that value for every `t`.
#[kani::proof]
fn unit_lerp_of_equal_end_points_is_exact() {
    let value = any_finite();

    assert!(any_unit().lerp(value, value) == value);
}

/// `SignedUnitInterval::new` accepts exactly `[-1, 1]`.
#[kani::proof]
fn signed_new_accepts_exactly_the_interval() {
    let value: f32 = kani::any();

    match SignedUnitInterval::new(value) {
        Some(signed) => assert_signed(signed),
        None => assert!(!(-1.0..=1.0).contains(&value)),
    }
}

/// `SignedUnitInterval::saturating` yields a valid value for every input, `NaN` included.
#[kani::proof]
fn signed_saturating_is_in_range() {
    assert_signed(SignedUnitInterval::saturating(kani::any::<f32>()));
}

/// The product of two signed values, and of a signed and a unit value, stays in range.
#[kani::proof]
fn signed_mul_is_closed() {
    let signed = any_signed();

    assert_signed(signed * any_signed());
    assert_signed(signed * any_unit());
}

/// Negation, `abs` and `midpoint` stay in range and do not panic.
#[kani::proof]
fn signed_unary_operations_are_closed() {
    let signed = any_signed();

    assert_signed(-signed);
    assert_signed(signed.midpoint(any_signed()));
    assert!((0.0..=1.0).contains(&signed.abs().get()));
}

/// `saturating_div` stays in `[-1, 1]`, also for division by zero.
#[kani::proof]
fn signed_saturating_div_is_in_range() {
    assert_signed(any_signed().saturating_div(any_signed()));
}
