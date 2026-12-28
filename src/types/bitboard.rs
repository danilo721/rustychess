// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::types::lut::{ANTI_DIAGONALS, DIAGONALS, FILES, RANKS};
use bits::{difference, mask, shift};
use std::fmt::{Display, Formatter, Result};
use std::ops::{Add, AddAssign, BitAnd, Sub, SubAssign};

// ---------------------------------------------------------------------------
// Bitboard
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bitboard(u64);

impl Bitboard {
    pub const EMPTY: Bitboard = Bitboard(0u64);
    pub const FULL: Bitboard = Bitboard(u64::MAX);
    // ---------------------------------------------------------------------------
    // CONSTRUCTORS
    // ---------------------------------------------------------------------------
    pub fn from_index(index: usize) -> Bitboard {
        Bitboard(1u64 << index)
    }
    pub fn from_u64(value: u64) -> Bitboard {
        Bitboard(value)
    }
    pub fn rank(index: usize) -> Bitboard {
        Bitboard(RANKS[index])
    }
    pub fn file(index: usize) -> Bitboard {
        Bitboard(FILES[index])
    }
    //Masks
    pub fn create_mask(index: u8, fill: u8) -> Bitboard {
        Bitboard(mask::<u64>(index, fill).unwrap_or(0u64))
    }
    pub fn mask_between(first: &Bitboard, second: &Bitboard) -> Bitboard {
        let first_index = first.index() as u8;
        let second_index = second.index() as u8;
        let lower_index = first_index.min(second_index);
        let upper_index = first_index.max(second_index);
        //Return
        Self::create_mask(lower_index + 1, upper_index - lower_index - 1)
    }
    //Notation
    pub fn from_algebra(position: &str) -> Bitboard {
        if position == "-" {
            return Bitboard::EMPTY;
        }
        let [file, rank] = position.as_bytes() else {
            return Bitboard::EMPTY;
        };

        if !(*file >= b'a' && *file <= b'h' && *rank >= b'1' && *rank <= b'8') {
            return Bitboard::EMPTY;
        }

        let y: u8 = rank - b'1';
        let x: u8 = 7 - (file - b'a');

        Bitboard::from_index((y * 8 + x) as usize)
    }
    // ---------------------------------------------------------------------------
    // GET
    // ---------------------------------------------------------------------------
    pub fn get_down_mask(&self) -> Bitboard {
        if self.0 == 0 {
            return Bitboard::EMPTY;
        }
        Bitboard(self.0 - 1)
    }
    pub fn count_pieces(&self) -> u8 {
        self.0.count_ones() as u8
    }
    pub fn index(&self) -> usize {
        if self.0 == 0 {
            return 0;
        }
        self.0.trailing_zeros() as usize
    }
    pub fn trailing_zeros(&self) -> usize {
        self.0.trailing_zeros() as usize
    }
    pub fn leading_zeros(&self) -> usize {
        self.0.leading_zeros() as usize
    }
    //Get Rays
    pub fn get_diagonal(&self) -> Bitboard {
        let index = self.index() as usize;
        let diag_index = (index % 8) + (index / 8);
        Bitboard(DIAGONALS[diag_index])
    }
    pub fn get_anti_diagonal(&self) -> Bitboard {
        let index = self.index() as usize;
        let anti_index = (7 - (index % 8)) + (index / 8);
        Bitboard(ANTI_DIAGONALS[anti_index])
    }
    pub fn get_file(&self) -> Bitboard {
        let file_index = (self.index() % 8) as usize;
        Bitboard(FILES[file_index])
    }
    pub fn get_rank(&self) -> Bitboard {
        let rank_index = (self.index() / 8) as usize;
        Bitboard(RANKS[rank_index])
    }
    //Get changed Bitboard
    pub fn get_shifted(&self, offset: i8) -> Bitboard {
        Bitboard(shift(self.0, offset))
    }
    #[inline]
    pub fn line_attacks(&self, occupancy: Bitboard, line: Bitboard) -> Bitboard {
        let occupied = (occupancy.0 & line.0) | self.0;
        let forward = occupied.wrapping_sub(self.0 << 1);
        let reverse = occupied
            .reverse_bits()
            .wrapping_sub(self.0.reverse_bits() << 1)
            .reverse_bits();
        Bitboard((forward ^ reverse) & line.0)
    }
    // ---------------------------------------------------------------------------
    // COMPERATORS
    // ---------------------------------------------------------------------------
    pub fn and(&self, n: &Bitboard) -> bool {
        self.0 & n.0 != 0u64
    }
    pub fn and_u64(&self, n: u64) -> bool {
        self.0 & n != 0u64
    }
    pub fn is_empty(&self) -> bool {
        self.0 == 0u64
    }
    pub fn on_same_square_color(&self, n: &Bitboard) -> bool {
        const WHITE_SQUARES: u64 = 0x55AA55AA55AA55AA;
        const BLACK_SQUARES: u64 = 0xAA55AA55AA55AA55;
        if self.0 & n.0 & WHITE_SQUARES != 0 || self.0 & n.0 & BLACK_SQUARES != 0 {
            true
        } else {
            false
        }
    }
    // ---------------------------------------------------------------------------
    // CONVERT
    // ---------------------------------------------------------------------------
    //Notation
    pub fn to_algebra(&self) -> String {
        let y = self.trailing_zeros() / 8;
        let x = self.trailing_zeros() % 8;

        let file = (8 - x - 1) as u8 + b'a';
        let rank = y as u8 + b'1';

        format!("{}{}", file as char, rank as char)
    }
    // ---------------------------------------------------------------------------
    // PRINT
    // ---------------------------------------------------------------------------
    pub fn print_as_board(&self, header: &str) {
        for _ in 0..((31 - header.len()) / 2) {
            print!("#")
        }
        print!(" {} ", header);
        for _ in 0..((31 - header.len()) / 2) {
            print!("#")
        }
        println!("");
        println!("--------------------------------");
        for position in Bitboard::FULL.rev() {
            if *self & position != Bitboard::EMPTY {
                print!(" X ");
            } else {
                print!("   ");
            }
            print!("|");
            if position.index() % 8 == 0 {
                println!("");
                println!("--------------------------------");
            }
        }
        println!("################################");
    }
}

//Iterator
impl Iterator for Bitboard {
    type Item = Bitboard;
    #[inline]
    fn next(&mut self) -> Option<Bitboard> {
        if self.0 == 0 {
            return None;
        }
        let value = self.0 & self.0.wrapping_neg(); // isolate lowest set bit
        self.0 ^= value;
        Some(Bitboard(value))
    }
}

impl DoubleEndedIterator for Bitboard {
    #[inline]
    fn next_back(&mut self) -> Option<Bitboard> {
        if self.0 == 0 {
            return None;
        }
        let index = 63 - self.0.leading_zeros(); // isolate highest set bit
        let value = 1u64 << index;
        self.0 ^= value;
        Some(Bitboard(value))
    }
}

//Display
impl Display for Bitboard {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for byte_index in 0..8 {
            if byte_index > 0 {
                write!(f, "_")?;
            }
            let shift = 56 - byte_index * 8;
            write!(f, "{:08b}", (self.0 >> shift) as u8)?;
        }
        Ok(())
    }
}

// Add implementation
impl Add for Bitboard {
    type Output = Bitboard;

    #[inline]
    fn add(self, other: Bitboard) -> Bitboard {
        Bitboard(self.0 | other.0)
    }
}

impl AddAssign for Bitboard {
    #[inline]
    fn add_assign(&mut self, other: Bitboard) {
        self.0 |= other.0
    }
}

// Sub implementation
impl Sub for Bitboard {
    type Output = Bitboard;

    #[inline]
    fn sub(self, other: Bitboard) -> Bitboard {
        Bitboard(difference(self.0, other.0))
    }
}

impl SubAssign for Bitboard {
    #[inline]
    fn sub_assign(&mut self, other: Bitboard) {
        self.0 = difference(self.0, other.0)
    }
}

//And impl
impl BitAnd for Bitboard {
    type Output = Bitboard;

    #[inline]
    fn bitand(self, other: Bitboard) -> Bitboard {
        Bitboard(self.0 & other.0)
    }
}
