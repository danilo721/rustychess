// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------

use crate::types::lut::{ALL_CASTLE_OCCUPANCY_RAYS, ALL_CASTLE_RAYS};
use crate::types::{Bitboard, Color};

// ---------------------------------------------------------------------------
// ### Castling
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Castling(u8);

impl Castling {
    //Castling Value
    pub const EMPTY: Castling = Castling(0);
    pub const ALL: Castling = Castling(15);
    //Add Castle Option
    pub fn add(&mut self, flag: CastleFlags) {
        self.0 |= flag.int();
    }
    //Remove Castle Option
    pub fn remove(&mut self, flag: CastleFlags) {
        self.0 &= !flag.int();
    }
    //Remove Castle Flags by Color
    pub fn remove_color_flags(&mut self, color: Color) {
        match color {
            Color::White => {
                self.remove(CastleFlags::WhiteKingSide);
                self.remove(CastleFlags::WhiteQueenSide);
            }
            Color::Black => {
                self.remove(CastleFlags::BlackKingSide);
                self.remove(CastleFlags::BlackQueenSide);
            }
        }
    }
    //Remove Castle Flags by Rook movement
    pub fn remove_castling_right_for_rook(&mut self, color: Color, square_index: usize) {
        let flag = match (color, square_index) {
            (Color::White, 0) => CastleFlags::WhiteKingSide,
            (Color::White, 7) => CastleFlags::WhiteQueenSide,
            (Color::Black, 56) => CastleFlags::BlackKingSide,
            (Color::Black, 63) => CastleFlags::BlackQueenSide,
            //This is unreachable
            _ => return,
        };
        self.remove(flag);
    }

    //Check Castle Option
    pub fn check_flag(&self, flag: CastleFlags) -> bool {
        self.0 & flag.int() != 0u8
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CastleFlags {
    WhiteKingSide = 1,
    WhiteQueenSide = 5,
    BlackKingSide = 57,
    BlackQueenSide = 61,
}

impl CastleFlags {
    //All Flags
    pub const ALL: [[CastleFlags; 2]; 2] = [
        [CastleFlags::WhiteKingSide, CastleFlags::WhiteQueenSide],
        [CastleFlags::BlackKingSide, CastleFlags::BlackQueenSide],
    ];
    //Castle Flags to Integer Value
    #[inline]
    fn int(self) -> u8 {
        match self {
            CastleFlags::WhiteKingSide => 1,
            CastleFlags::WhiteQueenSide => 2,
            CastleFlags::BlackKingSide => 4,
            CastleFlags::BlackQueenSide => 8,
        }
    }
    //Castle Flags Index
    #[inline]
    pub fn king_destination(self) -> usize {
        self as usize
    }
    //Castle Occupancy Sensitive Ray
    #[inline]
    pub fn check_occupancy_ray(&self, occupancy: &Bitboard) -> bool {
        match self {
            CastleFlags::WhiteKingSide => occupancy.and_u64(ALL_CASTLE_OCCUPANCY_RAYS[0]),
            CastleFlags::WhiteQueenSide => occupancy.and_u64(ALL_CASTLE_OCCUPANCY_RAYS[1]),
            CastleFlags::BlackKingSide => occupancy.and_u64(ALL_CASTLE_OCCUPANCY_RAYS[2]),
            CastleFlags::BlackQueenSide => occupancy.and_u64(ALL_CASTLE_OCCUPANCY_RAYS[3]),
        }
    }
    //Castle Check Sensitive Ray
    #[inline]
    pub fn check_checks_ray(&self, attacked_squares: &Bitboard) -> bool {
        match self {
            CastleFlags::WhiteKingSide => attacked_squares.and_u64(ALL_CASTLE_RAYS[0]),
            CastleFlags::WhiteQueenSide => attacked_squares.and_u64(ALL_CASTLE_RAYS[1]),
            CastleFlags::BlackKingSide => attacked_squares.and_u64(ALL_CASTLE_RAYS[2]),
            CastleFlags::BlackQueenSide => attacked_squares.and_u64(ALL_CASTLE_RAYS[3]),
        }
    }
}
