use core::borrow::Borrow;
use core::cmp::Ordering;

use malachite_base::num::arithmetic::traits::{Ceiling, CheckedDiv as MalachiteCheckedDiv, Sign};
use malachite_q::Rational;
use num_cc::{
    CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, DivCeil, IsPositive, IsZero, SaturatingDiv,
    SaturatingSub, Signed, Zero,
};

use crate::Number;

impl Signed for Number {
    fn signum(&self) -> Self {
        match self.0.sign() {
            Ordering::Less => Self::new_i64(-1),
            Ordering::Equal => Self::ZERO,
            Ordering::Greater => Self::new_i64(1),
        }
    }
}

impl IsPositive for Number {
    fn is_positive(&self) -> bool {
        self.0.sign().is_gt()
    }
}

impl Zero for Number {
    const ZERO: Self = Self::new_i64(0);
}

impl IsZero for Number {
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

impl<Rhs: Borrow<Number>> CheckedDiv<Rhs> for Number {
    type Output = Self;

    fn checked_div(&self, rhs: Rhs) -> Option<Self::Output> {
        MalachiteCheckedDiv::checked_div(&self.0, &rhs.borrow().0).map(Self)
    }
}

impl<Rhs: Borrow<Number>> DivCeil<Rhs> for Number {
    type Output = Self;

    fn div_ceil(&self, rhs: Rhs) -> Self::Output {
        let quotient = &self.0 / &rhs.borrow().0;
        Self(Rational::from(quotient.ceiling()))
    }
}

impl<Rhs: Borrow<Number>> CheckedMul<Rhs> for Number {
    type Output = Self;

    fn checked_mul(&self, rhs: Rhs) -> Option<Self::Output> {
        Some(Self(&self.0 * &rhs.borrow().0))
    }
}

impl CheckedAdd<&Number> for &Number {
    type Output = Number;

    fn checked_add(&self, rhs: &Number) -> Option<Self::Output> {
        Some(Number(&self.0 + &rhs.0))
    }
}

impl CheckedSub<&Number> for &Number {
    type Output = Number;

    fn checked_sub(&self, rhs: &Number) -> Option<Self::Output> {
        Some(Number(&self.0 - &rhs.0))
    }
}

impl SaturatingSub<&Number> for &Number {
    type Output = Number;

    fn saturating_sub(&self, rhs: &Number) -> Self::Output {
        Number(&self.0 - &rhs.0)
    }
}

impl SaturatingDiv<&Number> for &Number {
    type Output = Number;

    fn saturating_div(&self, rhs: &Number) -> Self::Output {
        Number(&self.0 / &rhs.0)
    }
}
