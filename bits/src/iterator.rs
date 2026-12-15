// ---------------------------------------------------------------------------
// Dependencies Import
// ---------------------------------------------------------------------------
use crate::types::Bit;
use std::marker::PhantomData;
use std::ops::BitXor;

pub trait BitOutput<T> {
    type Item;
    fn make(index: usize, value: T) -> Self::Item;
}

pub struct Index;
pub struct Value;
pub struct EnumeratedValues;

impl<T> BitOutput<T> for Index {
    type Item = usize;
    #[inline]
    fn make(index: usize, _: T) -> usize {
        index
    }
}

impl<T> BitOutput<T> for Value {
    type Item = T;
    #[inline]
    fn make(_: usize, value: T) -> T {
        value
    }
}

impl<T> BitOutput<T> for EnumeratedValues {
    type Item = (usize, T);
    #[inline]
    fn make(index: usize, value: T) -> (usize, T) {
        (index, value)
    }
}

pub struct BitIter<T, M> {
    bits: T,
    _mode: PhantomData<M>,
}

impl<T> BitIter<T, Index> {
    pub fn indices(bits: T) -> Self {
        Self {
            bits,
            _mode: PhantomData,
        }
    }
}
impl<T> BitIter<T, Value> {
    pub fn values(bits: T) -> Self {
        Self {
            bits,
            _mode: PhantomData,
        }
    }
}
impl<T> BitIter<T, EnumeratedValues> {
    pub fn enumerated_values(bits: T) -> Self {
        Self {
            bits,
            _mode: PhantomData,
        }
    }
}

impl<T, M> Iterator for BitIter<T, M>
where
    T: Bit + Copy + BitXor<Output = T>,
    M: BitOutput<T>,
{
    type Item = M::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.bits == T::ZERO {
            return None;
        }
        let index = self.bits.tz() as usize;
        let rest = self.bits.clear_lowest_set_bit();
        let value = self.bits ^ rest; // isolated lowest bit
        self.bits = rest;
        Some(M::make(index, value))
    }
}
