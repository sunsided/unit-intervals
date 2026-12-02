//! Trait implementations that [`UnitInterval`](crate::UnitInterval) and
//! [`SignedUnitInterval`](crate::SignedUnitInterval) share.
//!
//! Both types keep the same checked construction path, so one macro generates
//! the code for both. This keeps the two types from drifting apart.

use crate::UnitIntervalFloat;

/// Linearly interpolates from `start` to `end` at the position `t`.
///
/// Both interval types use this function for `lerp`. For finite `start` and
/// `end`, the result is exactly `start` at `t = 0`, exactly `end` at `t = 1`,
/// and exactly `start` when `start == end`.
pub(crate) fn lerp<T: UnitIntervalFloat>(t: T, start: T, end: T) -> T {
    let span = end - start;

    // The subtraction overflowed. Use the form that does not need the span.
    // It is exact at the end points but not for `start == end`, which cannot
    // overflow.
    if !is_finite(span) {
        return start * (T::ONE - t) + end * t;
    }

    // Interpolate from the nearer end point.
    if t < T::HALF {
        start + span * t
    } else {
        end - span * (T::ONE - t)
    }
}

/// Returns whether `value` is finite.
///
/// `value * 0` is zero for a finite value and `NaN` for infinities and `NaN`.
/// [`UnitIntervalFloat`] has no `is_finite`, so this test uses the operators.
fn is_finite<T: UnitIntervalFloat>(value: T) -> bool {
    value * T::ZERO == T::ZERO
}

/// Raises `base` to the power `exp` with square-and-multiply.
///
/// The loop runs at most 64 times. The caller supplies the multiplicative
/// identity as `one`, so the helper works for each interval type.
#[cfg(feature = "num-traits")]
pub(crate) fn pow_by_squaring<V>(one: V, base: V, exp: u64) -> V
where
    V: Copy + core::ops::Mul<Output = V>,
{
    let mut result = one;
    let mut factor = base;
    let mut exp = exp;

    while exp != 0 {
        if exp & 1 == 1 {
            result = result * factor;
        }

        exp >>= 1;
        // After the last bit this squares once more. The result is not used.
        factor = factor * factor;
    }

    result
}

/// Implements the shared serde, rkyv and num-traits support for an interval type.
///
/// - `$ty`: the interval wrapper type.
/// - `$archived`: the rkyv archived type that the `Archive` derive generates.
/// - `$error`: the error type for out-of-range values.
///
/// Every decode or conversion path goes through `$ty::new`, so it rejects
/// out-of-range values and `NaN`.
macro_rules! impl_shared_traits {
    ($ty:ident, $archived:ident, $error:ident) => {
        #[cfg(feature = "rkyv")]
        #[cfg_attr(docsrs, doc(cfg(feature = "rkyv")))]
        impl<T, D> ::rkyv::Deserialize<$ty<T>, D> for $archived<T>
        where
            T: ::rkyv::Archive + $crate::UnitIntervalFloat,
            T::Archived: ::rkyv::Deserialize<T, D>,
            D: ::rkyv::rancor::Fallible + ?Sized,
            D::Error: ::rkyv::rancor::Source,
        {
            #[inline]
            fn deserialize(&self, deserializer: &mut D) -> Result<$ty<T>, D::Error> {
                let value = ::rkyv::Deserialize::deserialize(&self.0, deserializer)?;

                if let Some(value) = $ty::new(value) {
                    Ok(value)
                } else {
                    ::rkyv::rancor::fail!($error);
                }
            }
        }

        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl<T: ::serde::Serialize> ::serde::Serialize for $ty<T> {
            #[inline]
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                ::serde::Serialize::serialize(&self.0, serializer)
            }
        }

        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl<'de, T> ::serde::Deserialize<'de> for $ty<T>
        where
            T: $crate::UnitIntervalFloat + ::serde::Deserialize<'de>,
        {
            #[inline]
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                // Serialization stores only the inner value. The data format
                // cannot show that the value was checked before. Thus decode
                // the raw float and send it through `new`, the same path as
                // `TryFrom<T>`. Out-of-range values and `NaN` then become
                // ordinary deserialization errors.
                let value = T::deserialize(deserializer)?;

                Self::new(value).ok_or_else(|| ::serde::de::Error::custom($error))
            }
        }

        #[cfg(feature = "num-traits")]
        impl_shared_traits!(@num_traits $ty, f32);
        #[cfg(feature = "num-traits")]
        impl_shared_traits!(@num_traits $ty, f64);
        #[cfg(feature = "num-traits")]
        impl_shared_traits!(@pow $ty, u8, u16, u32, usize);

        #[cfg(feature = "num-traits")]
        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::AsPrimitive<$ty<f64>> for $ty<f32> {
            #[inline]
            fn as_(self) -> $ty<f64> {
                $ty::from_inner(f64::from(self.0))
            }
        }

        #[cfg(feature = "num-traits")]
        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::AsPrimitive<$ty<f32>> for $ty<f64> {
            #[inline]
            fn as_(self) -> $ty<f32> {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "rounding to f32 keeps a value in the interval inside the interval"
                )]
                let narrowed = self.0 as f32;

                $ty::from_inner(narrowed)
            }
        }
    };

    (@num_traits $ty:ident, $float:ty) => {
        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::ToPrimitive for $ty<$float> {
            // The default integer conversions go through `to_i64` and
            // `to_u64`. That gives the same result for values in [-1, 1].
            #[inline]
            fn to_i64(&self) -> Option<i64> {
                ::num_traits::ToPrimitive::to_i64(&self.0)
            }

            #[inline]
            fn to_u64(&self) -> Option<u64> {
                ::num_traits::ToPrimitive::to_u64(&self.0)
            }

            // The default float conversions go through integers and lose the
            // fraction, so these two must forward to the inner float.
            #[inline]
            fn to_f32(&self) -> Option<f32> {
                ::num_traits::ToPrimitive::to_f32(&self.0)
            }

            #[inline]
            fn to_f64(&self) -> Option<f64> {
                ::num_traits::ToPrimitive::to_f64(&self.0)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::FromPrimitive for $ty<$float> {
            #[inline]
            fn from_i64(n: i64) -> Option<Self> {
                <$float as ::num_traits::FromPrimitive>::from_i64(n).and_then(Self::new)
            }

            #[inline]
            fn from_u64(n: u64) -> Option<Self> {
                <$float as ::num_traits::FromPrimitive>::from_u64(n).and_then(Self::new)
            }

            #[inline]
            fn from_f32(n: f32) -> Option<Self> {
                <$float as ::num_traits::FromPrimitive>::from_f32(n).and_then(Self::new)
            }

            #[inline]
            fn from_f64(n: f64) -> Option<Self> {
                <$float as ::num_traits::FromPrimitive>::from_f64(n).and_then(Self::new)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::NumCast for $ty<$float> {
            #[inline]
            fn from<N: ::num_traits::ToPrimitive>(n: N) -> Option<Self> {
                <$float as ::num_traits::NumCast>::from(n).and_then(Self::new)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::One for $ty<$float> {
            #[inline]
            fn one() -> Self {
                Self::ONE
            }

            #[inline]
            fn is_one(&self) -> bool {
                $ty::is_one(*self)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::ConstOne for $ty<$float> {
            const ONE: Self = Self::ONE;
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::ToBytes for $ty<$float> {
            type Bytes = <$float as ::num_traits::ToBytes>::Bytes;

            #[inline]
            fn to_be_bytes(&self) -> Self::Bytes {
                self.0.to_be_bytes()
            }

            #[inline]
            fn to_le_bytes(&self) -> Self::Bytes {
                self.0.to_le_bytes()
            }

            #[inline]
            fn to_ne_bytes(&self) -> Self::Bytes {
                self.0.to_ne_bytes()
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::ops::checked::CheckedMul for $ty<$float> {
            #[inline]
            fn checked_mul(&self, v: &Self) -> Option<Self> {
                Some(*self * *v)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::ops::saturating::SaturatingMul for $ty<$float> {
            #[inline]
            fn saturating_mul(&self, v: &Self) -> Self {
                *self * *v
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::AsPrimitive<f32> for $ty<$float> {
            #[inline]
            fn as_(self) -> f32 {
                ::num_traits::AsPrimitive::<f32>::as_(self.0)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::AsPrimitive<f64> for $ty<$float> {
            #[inline]
            fn as_(self) -> f64 {
                ::num_traits::AsPrimitive::<f64>::as_(self.0)
            }
        }

        #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
        impl ::num_traits::AsPrimitive<$ty<$float>> for $ty<$float> {
            #[inline]
            fn as_(self) -> Self {
                self
            }
        }
    };

    (@pow $ty:ident, $($rhs:ty),+) => {
        $(
            #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
            impl<T: $crate::UnitIntervalFloat> ::num_traits::Pow<$rhs> for $ty<T> {
                type Output = Self;

                #[inline]
                fn pow(self, rhs: $rhs) -> Self::Output {
                    // `usize` is at most 64 bits on all supported targets. A
                    // wider value saturates, and the result is then near zero.
                    let exp = u64::try_from(rhs).unwrap_or(u64::MAX);

                    $crate::shared::pow_by_squaring($ty::ONE, self, exp)
                }
            }

            #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
            impl<T: $crate::UnitIntervalFloat> ::num_traits::Pow<&$rhs> for $ty<T> {
                type Output = Self;

                #[inline]
                fn pow(self, rhs: &$rhs) -> Self::Output {
                    ::num_traits::Pow::pow(self, *rhs)
                }
            }

            #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
            impl<T: $crate::UnitIntervalFloat> ::num_traits::Pow<$rhs> for &$ty<T> {
                type Output = $ty<T>;

                #[inline]
                fn pow(self, rhs: $rhs) -> Self::Output {
                    ::num_traits::Pow::pow(*self, rhs)
                }
            }

            #[cfg_attr(docsrs, doc(cfg(feature = "num-traits")))]
            impl<T: $crate::UnitIntervalFloat> ::num_traits::Pow<&$rhs> for &$ty<T> {
                type Output = $ty<T>;

                #[inline]
                fn pow(self, rhs: &$rhs) -> Self::Output {
                    ::num_traits::Pow::pow(*self, *rhs)
                }
            }
        )+
    };
}
