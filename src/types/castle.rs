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

#[cfg(test)]
mod tests {
    use super::{CastleFlags, Castling};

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
}
