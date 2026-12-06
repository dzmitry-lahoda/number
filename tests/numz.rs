#![cfg(feature = "numz")]

use num_cc::{
    CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, DivCeil, IsPositive, IsZero, SaturatingDiv,
    SaturatingSub, Signed, Zero,
};
use number::{Number, num};

#[test]
fn classifies_signed_rationals() {
    assert!(Number::ZERO.is_zero());
    assert!(!Number::ZERO.is_positive());
    assert_eq!(Number::ZERO.signum(), Number::ZERO);
    assert!(!num!(-1 / 3).is_positive());
    assert_eq!(num!(-1 / 3).signum(), num!(-1));
    assert!(num!(1 / 3).is_positive());
    assert!(!num!(1 / 3).is_zero());
    assert_eq!(num!(1 / 3).signum(), num!(1));
}

#[test]
fn checks_arithmetic_without_rounding() {
    let lhs = num!(3 / 4);
    let rhs = num!(2 / 3);

    assert_eq!((&lhs).checked_add(&rhs), Some(num!(17 / 12)));
    assert_eq!((&lhs).checked_sub(&rhs), Some(num!(1 / 12)));
    assert_eq!(lhs.checked_mul(rhs.clone()), Some(num!(1 / 2)));
    assert_eq!(lhs.checked_div(&rhs), Some(num!(9 / 8)));
    assert_eq!(lhs.checked_div(Number::ZERO), None);
}

#[test]
fn rounds_division_toward_positive_infinity() {
    assert_eq!(num!(3 / 4).div_ceil(num!(2 / 3)), num!(2));
    assert_eq!(num!(-3 / 4).div_ceil(num!(2 / 3)), num!(-1));
    assert_eq!(num!(3 / 4).div_ceil(num!(-2 / 3)), num!(-1));
    assert_eq!(num!(-3 / 4).div_ceil(num!(-2 / 3)), num!(2));
    assert_eq!(num!(3 / 4).div_ceil(num!(3 / 8)), num!(2));
}

#[test]
fn saturating_arithmetic_preserves_unbounded_results() {
    let lhs = &num!(2 / 3);
    let rhs = &num!(3 / 4);

    assert_eq!(lhs.saturating_sub(rhs), num!(-1 / 12));
    assert_eq!(lhs.saturating_div(rhs), num!(8 / 9));
}
