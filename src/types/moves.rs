// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::types::{Bitboard, Piece};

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

#[cfg(test)]
mod tests {
    use super::{Move, MoveList};
    use crate::types::{Bitboard, Piece};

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
