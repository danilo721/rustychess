// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::types::{Bitboard, Piece};
use bits::difference;

// ---------------------------------------------------------------------------
// ### Move
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy)]
pub struct Move(u16);

impl Move {
    pub const EMPTY: Move = Move(0);
    pub const CAPTURE: u16 = 0b0001_000000_000000;
    pub const CASTLE: u16 = 0b0010_000000_000000;
    pub const EN_PASSANT: u16 = 0b0100_000000_000000;
    const QUEEN_PROMOTION: u16 = 0b0110_000000_000000;
    const ROOK_PROMOTION: u16 = 0b1000_000000_000000;
    const BISHOP_PROMOTION: u16 = 0b1010_000000_000000;
    const KNIGHT_PROMOTION: u16 = 0b1110_000000_000000;

    // ---------------------------------------------------------------------------
    // Constructors
    // ---------------------------------------------------------------------------
    pub fn new(from: Bitboard, to: Bitboard, flag: u16) -> Move {
        Move((from.index() as u16) | ((to.index() as u16) << 6) | (flag))
    }

    // ---------------------------------------------------------------------------
    // GET
    // ---------------------------------------------------------------------------
    pub fn from_index(&self) -> usize {
        (self.0 & 0x3f) as usize
    }

    pub fn from(&self) -> Bitboard {
        Bitboard::from_index(self.from_index())
    }

    pub fn to_index(&self) -> usize {
        ((self.0 >> 6) & 0x3f) as usize
    }

    pub fn to(&self) -> Bitboard {
        Bitboard::from_index(self.to_index())
    }

    pub fn get_promotion_type(&self) -> Piece {
        match self.0 & 0xE000 {
            Self::QUEEN_PROMOTION => Piece::Queen,
            Self::ROOK_PROMOTION => Piece::Rook,
            Self::BISHOP_PROMOTION => Piece::Bishop,
            Self::KNIGHT_PROMOTION => Piece::Knight,
            _ => Piece::None,
        }
    }

    // ---------------------------------------------------------------------------
    // Manipulate move
    // ---------------------------------------------------------------------------

    pub fn add_capture(&mut self) {
        self.0 |= Self::CAPTURE
    }

    pub fn add_promotion(&mut self, promotion: Piece) {
        //Clear Piece
        self.0 = difference(self.0, 0xE000);
        //Find right flag
        let flag = match promotion {
            Piece::Queen => Self::QUEEN_PROMOTION,
            Piece::Rook => Self::ROOK_PROMOTION,
            Piece::Bishop => Self::BISHOP_PROMOTION,
            Piece::Knight => Self::KNIGHT_PROMOTION,
            _ => panic!("Promotion must be to a queen, rook, bishop, or knight"),
        };
        //Add flag to move
        self.0 |= flag
    }

    // ---------------------------------------------------------------------------
    // Move Flag Checkers
    // ---------------------------------------------------------------------------

    pub fn is_castle(&self) -> bool {
        self.0 & 0xE000 == Self::CASTLE
    }

    pub fn is_en_passant(&self) -> bool {
        self.0 & 0xE000 == Self::EN_PASSANT
    }

    pub fn is_capture(&self) -> bool {
        self.0 & Self::CAPTURE != 0
    }

    // ---------------------------------------------------------------------------
    // CONVERT
    // ---------------------------------------------------------------------------
    //TODO Unused
    pub fn to_compressed(&self) -> u16 {
        self.0
    }
    // ---------------------------------------------------------------------------
    // PRINT
    // ---------------------------------------------------------------------------
    pub fn to_san(&self) {
        println!(
            "{}  →  {}",
            self.from().to_algebra(),
            self.to().to_algebra()
        )
    }
}

impl PartialEq for Move {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

// ---------------------------------------------------------------------------
// ### Movelist
// ---------------------------------------------------------------------------
#[derive(Debug, Copy, Clone)]
pub struct MoveList {
    moves: [Move; 218], // no legal chess position has more than 218 moves
    len: usize,
}

impl MoveList {
    pub const EMPTY: MoveList = MoveList {
        moves: [Move::EMPTY; 218],
        len: 0,
    };
    // ---------------------------------------------------------------------------
    // MOVELIST MANIPULATION
    // ---------------------------------------------------------------------------
    pub fn add(&mut self, mv: Move) {
        self.moves[self.len] = mv;
        self.len += 1;
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    // ---------------------------------------------------------------------------
    // GET
    // ---------------------------------------------------------------------------
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    // ---------------------------------------------------------------------------
    // ITERATION
    // ---------------------------------------------------------------------------
    pub fn iter(&self) -> impl Iterator<Item = &Move> {
        self.moves[..self.len].iter()
    }
    // ---------------------------------------------------------------------------
    // BOOL CHECKERS
    // ---------------------------------------------------------------------------
    pub fn contains(&self, mv: Move) -> bool {
        self.moves[..self.len].contains(&mv)
    }
}
