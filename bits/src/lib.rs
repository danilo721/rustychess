// ---------------------------------------------------------------------------
// Dependencies Import
// ---------------------------------------------------------------------------
use std::{
    fmt::Binary,
    ops::{BitAnd, BitOr, BitXor, Not, Shl, Shr, Sub},
};

pub mod iterator;
pub mod types;

pub use iterator::*;
pub use types::*;

// ---------------------------------------------------------------------------
// Basic operations on whole word
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Difference - Clear
// Keep bits that are different between numbers
//      01011
//      00111
//  ->  01000
// ---------------------------------------------------------------------------

pub fn difference<T>(word: T, clear: T) -> T
where
    T: BitAnd<Output = T> + Not<Output = T>,
{
    word & !clear
}

// ---------------------------------------------------------------------------
// Basic operations
// ---------------------------------------------------------------------------

pub fn set<T>(word: T, index: u8) -> T
where
    T: Bit + BitOr<Output = T> + From<u8> + Shl<Output = T>,
{
    assert!(index < T::BITS as u8, "Left shift with overflow attempted.");
    word | T::from(1) << T::from(index)
}

pub fn clear<T>(word: T, index: u8) -> T
where
    T: Bit + BitAnd<Output = T> + Not<Output = T> + From<u8> + Shl<Output = T>,
{
    assert!(index < T::BITS as u8, "Left shift with overflow attempted.");
    difference(word, T::from(1) << T::from(index))
}

pub fn toggle<T>(word: T, index: u8) -> T
where
    T: Bit + BitXor<Output = T> + From<u8> + Shl<Output = T>,
{
    assert!(index < T::BITS as u8, "Left shift with overflow attempted.");
    word ^ T::from(1) << T::from(index)
}

pub fn check<T>(word: T, index: u8) -> bool
where
    T: From<u8> + Shr<u8, Output = T> + BitAnd<T, Output = T> + PartialEq<T>,
{
    (word >> index) & T::from(1) == T::from(1)
}

// ---------------------------------------------------------------------------
// Advanced secure bitshift Operation
// Plus left shift, Minus value right shift
// ---------------------------------------------------------------------------

pub fn shift<T>(word: T, shift: i8) -> T
where
    T: Bit + Binary + From<u8> + Shl<u32, Output = T> + Shr<u32, Output = T>,
{
    let shift_abs: u32 = shift.unsigned_abs() as u32;
    if word == T::from(0) {
        return T::from(0);
    }
    if shift >= 0 {
        assert!(
            word.tz() + shift_abs < T::BITS,
            "Left shift with overflow attempted."
        );
        word << shift_abs
    } else {
        word >> shift_abs
    }
}

// ---------------------------------------------------------------------------
// Generating Bit Masks
// ---------------------------------------------------------------------------

pub fn mask<T>(index: u8, fill: u8) -> Option<T>
where
    T: Bit + From<u8> + Shl<u8, Output = T> + Sub<Output = T>,
{
    //Check for max bit size
    //The check is ">" here because in return value a subtract with 1 and i can have one more bit than in other operations
    if index >= T::BITS as u8 || fill >= T::BITS as u8 {
        return None;
    }
    if index + fill > T::BITS as u8 {
        return None;
    }
    Some(((T::from(1u8) << fill) - T::from(1u8)) << index)
}

// ---------------------------------------------------------------------------
// Bit Push
// Assume number is vec of bits, push number into the first
// ---------------------------------------------------------------------------

pub fn push<T, V>(word: T, push: V) -> T
where
    T: Bit + From<u8> + From<V> + BitOr<Output = T> + Shl<Output = T>,
    V: Bit,
{
    assert!(
        word.lz() >= V::BITS - push.lz(),
        "Pushed number can't fit into the first number."
    );
    (word << T::from((V::BITS - push.lz()) as u8)) | T::from(push)
}

#[macro_export]
macro_rules! push_many {
    ($word:expr) => {
        $word
    };

    ($word:expr, $push:expr $(, $rest:expr)* $(,)?) => {
        $crate::push_many!($crate::push($word, $push) $(, $rest)*)
    };
}

/*
// ---------------------------------------------------------------------------
// LEGACY
// ---------------------------------------------------------------------------


//Rerturns bits between two squares
pub fn bits_between<T>(first_square: T, second_square: T) -> Option<T>
where
    T: Bit
        + From<u8>
        + PartialEq
        + PartialOrd
        + Shr<u32, Output = T>
        + Sub<T, Output = T>
        + Shl<u32, Output = T>,
{
    if (first_square == T::from(0)) || (second_square == T::from(0)) {
        return None;
    }
    let (base, mut shift) = match first_square > second_square {
        true => (first_square, second_square.tz() + 1),
        false => (second_square, first_square.tz() + 1),
    };
    if shift == 64 {
        shift = 63
    }
    if base >> shift <= T::from(1) {
        return None;
    }
    Some(((base >> shift) - T::from(1)) << shift)
}

*/
