// ---------------------------------------------------------------------------
// Dependencies Import
// ---------------------------------------------------------------------------
use std::fmt::Debug;

// ---------------------------------------------------------------------------
// Traits
// ---------------------------------------------------------------------------

pub trait Bit: Copy + PartialEq + Debug {
    const BITS: u32;
    const ZERO: Self;
    fn tz(self) -> u32;
    fn lz(self) -> u32;
    fn clear_lowest_set_bit(self) -> Self;
    fn cast32(self) -> u32;
}

macro_rules! impl_bit {
    ($($t:ty),*) => {
        $(impl Bit for $t {
           const BITS:u32 = <$t>::BITS;
           const ZERO: Self = 0;
            #[inline]
            fn tz(self) -> u32 { <$t>::trailing_zeros(self) }
            #[inline]
            fn lz(self) -> u32 { <$t>::leading_zeros(self) }
            #[inline]
            fn clear_lowest_set_bit(self) -> Self { self & self.wrapping_sub(1) }
            #[inline]
            fn cast32(self) -> u32 { self as u32}
        })*
    };
}

impl_bit!(u8, u16, u32, u64, u128, usize);
