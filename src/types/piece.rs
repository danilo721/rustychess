// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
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
