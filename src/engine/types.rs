// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::bitboard::Bitboard;
use std::ops::Not;

// ---------------------------------------------------------------------------
// ### Color
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    White = 0,
    Black = 1,
}

impl Color {
    // All color types.
    pub const ALL: [Color; 2] = [Color::White, Color::Black];

    //Color as Index
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }
}

//Operator Not changes the value
impl Not for Color {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

// ---------------------------------------------------------------------------
// ### Piece type
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    Pawn = 0,
    Rook = 1,
    Knight = 2,
    Bishop = 3,
    Queen = 4,
    King = 5,
    None,
}

impl Piece {
    // All piece types in order.
    pub const ALL: [Piece; 6] = [
        Piece::Pawn,
        Piece::Rook,
        Piece::Knight,
        Piece::Bishop,
        Piece::Queen,
        Piece::King,
    ];
    //Piece as Index for Board Lookup
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }
    //Piece as material
    #[inline]
    pub fn material(&self) -> u8 {
        match self {
            Piece::Pawn => 1,
            Piece::Rook => 5,
            Piece::Knight | Piece::Bishop => 3,
            Piece::Queen => 9,
            Piece::King | Piece::None => 0,
        }
    }
    // Single uppercase letter for white, lowercase for black.
    #[inline]
    pub fn to_char(self, color: Color) -> char {
        let c: char = match self {
            Piece::Pawn => 'p',
            Piece::Rook => 'r',
            Piece::Knight => 'n',
            Piece::Bishop => 'b',
            Piece::Queen => 'q',
            Piece::King => 'k',
            Piece::None => ' ',
        };
        match color {
            Color::White => c.to_ascii_uppercase(),
            Color::Black => c,
        }
    }
    // Parse a piece character (case-insensitive for type; use separate color).
    #[inline]
    pub fn from_char(c: char) -> (Color, Piece) {
        let color: Color = if c.is_ascii_uppercase() {
            Color::White
        } else {
            Color::Black
        };
        let piece = match c.to_ascii_lowercase() {
            'p' => Piece::Pawn,
            'r' => Piece::Rook,
            'n' => Piece::Knight,
            'b' => Piece::Bishop,
            'q' => Piece::Queen,
            'k' => Piece::King,
            _ => Piece::None,
        };
        (color, piece)
    }
}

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
    //Check Castle Option
    pub fn check_flag(&self, flag: CastleFlags) -> bool {
        self.0 & flag.int() != 0u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CastleFlags {
    WhiteKingSide = 0,
    WhiteQueenSide = 1,
    BlackKingSide = 2,
    BlackQueenSide = 3,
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
    pub fn index(self) -> usize {
        self as usize
    }
}

// ---------------------------------------------------------------------------
// ### Move
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy)]
pub struct Move(u16);

impl Move {
    pub const EMPTY: Move = Move(0);

    // ---------------------------------------------------------------------------
    // Constructors
    // ---------------------------------------------------------------------------
    pub fn new(from: Bitboard, to: Bitboard) -> Move {
        if from == to {
            return Move::EMPTY;
        }
        Move((from.index() as u16 & 0x3f) | ((to.index() as u16 & 0x3f) << 6))
    }

    pub fn new_promotion(from: Bitboard, to: Bitboard, promotion: Piece) -> Move {
        let promotion_code = match promotion {
            Piece::Queen => 1,
            Piece::Rook => 2,
            Piece::Bishop => 3,
            Piece::Knight => 4,
            _ => panic!("Promotion must be to a queen, rook, bishop, or knight"),
        };
        Move(
            (from.index() as u16 & 0x3f)
                | ((to.index() as u16 & 0x3f) << 6)
                | (promotion_code << 12),
        )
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

    pub fn promotion(&self) -> Option<Piece> {
        match (self.0 >> 12) & 0x7 {
            1 => Some(Piece::Queen),
            2 => Some(Piece::Rook),
            3 => Some(Piece::Bishop),
            4 => Some(Piece::Knight),
            _ => None,
        }
    }

    // ---------------------------------------------------------------------------
    // CONVERT
    // ---------------------------------------------------------------------------
    pub fn to_compressed(&self) -> u16 {
        let promotion = match self.promotion() {
            Some(Piece::Rook) => 1,
            Some(Piece::Bishop) => 2,
            Some(Piece::Knight) => 3,
            _ => 0,
        };
        (self.from_index() as u16) | ((self.to_index() as u16) << 6) | (promotion << 12)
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
        self.from_index() == other.from_index()
            && self.to_index() == other.to_index()
            && self.promotion().unwrap_or(Piece::Queen) == other.promotion().unwrap_or(Piece::Queen)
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

// ---------------------------------------------------------------------------
// ### GameState type
// ---------------------------------------------------------------------------

#[derive(Debug)]
//Game Flow
pub enum GameState {
    None,
    GameInProgress,
    Checkmate,
    Stalemate,
    FiftyMoveDraw,
    InsufficiantMaterial,
    Resignation,
    DrawByAgreement,
    DrawByRepetition,
    DrawByInsu,
}

// ---------------------------------------------------------------------------
// ### Engine Errors
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum ChessError {
    InvalidFen,
}

#[derive(Debug)]
pub enum FenError {
    WrongFieldCount,
    BadPlacement,
    BadSideToMove,
    BadCastling,
    BadEnPassant,
    BadNumber,
}

#[cfg(test)]
mod tests {
    use super::{CastleFlags, Castling, Move, MoveList, Piece};
    use crate::engine::bitboard::Bitboard;

    #[test]
    fn removing_castling_rights_is_idempotent() {
        let mut castling = Castling::ALL;

        castling.remove(CastleFlags::WhiteKingSide);
        castling.remove(CastleFlags::WhiteKingSide);

        assert!(!castling.check_flag(CastleFlags::WhiteKingSide));
        assert!(castling.check_flag(CastleFlags::WhiteQueenSide));
        assert!(castling.check_flag(CastleFlags::BlackKingSide));
        assert!(castling.check_flag(CastleFlags::BlackQueenSide));
    }

    #[test]
    fn move_is_compact_and_retains_promotion_information() {
        let mv = Move::new_promotion(
            Bitboard::from_algebra("a7"),
            Bitboard::from_algebra("a8"),
            Piece::Knight,
        );

        assert_eq!(std::mem::size_of::<Move>(), 2);
        assert_eq!(mv.from(), Bitboard::from_algebra("a7"));
        assert_eq!(mv.to(), Bitboard::from_algebra("a8"));
        assert_eq!(mv.promotion(), Some(Piece::Knight));
    }

    #[test]
    fn clearing_a_move_list_excludes_stale_entries_from_contains() {
        let mv = Move::new(Bitboard::from_algebra("e2"), Bitboard::from_algebra("e4"));
        let mut moves = MoveList::EMPTY;
        moves.add(mv);
        assert!(moves.contains(mv));

        moves.clear();

        assert!(moves.is_empty());
        assert!(!moves.contains(mv));
    }
}
