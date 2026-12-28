// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::movegen::{
    bishop_attack, king_attack, knight_attack, pawns_attack, queen_attack, rook_attack,
};
use crate::types::{Bitboard, Color, Piece};

// ---------------------------------------------------------------------------
// Board Object
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Board {
    //Board
    pieces: [[Bitboard; 6]; 2],
    mailbox: [(Color, Piece); 64],
    //Metadata
    white_occupancy: Bitboard,
    black_occupancy: Bitboard,
    occupancy: Bitboard,
    white_material: u8,
    black_material: u8,
}

// ---------------------------------------------------------------------------
// Board Object Methods
// ---------------------------------------------------------------------------

impl Board {
    //Returns empty board
    pub const EMPTY: Board = Board {
        pieces: [[Bitboard::EMPTY; 6]; 2],
        mailbox: [(Color::White, Piece::None); 64],
        white_occupancy: Bitboard::EMPTY,
        black_occupancy: Bitboard::EMPTY,
        occupancy: Bitboard::EMPTY,
        white_material: 0,
        black_material: 0,
    };
    // ---------------------------------------------------------------------------
    // Constructors
    // ---------------------------------------------------------------------------

    //TODO Comment
    pub fn from_fen(fen_field: &str) -> Board {
        let mut board = Board::EMPTY;
        let mut rank: i32 = 7; // FEN starts at rank 8
        let mut file: i32 = 0; // a-file first

        for c in fen_field.chars() {
            match c {
                '/' => {
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => file += c.to_digit(10).unwrap() as i32,
                _ => {
                    let (color, piece) = Piece::from_char(c);
                    // your layout: h1 = 0, a8 = 63
                    let index = (rank * 8 + (7 - file)) as usize;
                    board.add_piece(color, piece, Bitboard::from_index(index));
                    file += 1;
                }
            }
        }
        board
    }

    // ---------------------------------------------------------------------------
    // GET
    // ---------------------------------------------------------------------------

    //Find a Color and Piece on certain square index
    pub fn piece_and_color_at_index(&self, index: usize) -> Option<(Color, Piece)> {
        let (color, piece) = *self.mailbox.get(index)?;
        if piece != Piece::None {
            return Some((color, piece));
        }
        None
    }

    //Find a Piece on certain square index
    pub fn piece_at_index(&self, index: usize) -> Option<Piece> {
        self.piece_and_color_at_index(index).map(|(_, piece)| piece)
    }

    //Find a Piece of certain color and type
    fn get_piece_bitboard_bytype(&self, piece_type: Piece) -> Bitboard {
        self.pieces[0][piece_type.index()] + self.pieces[1][piece_type.index()]
    }

    //Find a Piece of certain color and type
    pub fn get_piece_bitboard(&self, color: Color, piece_type: Piece) -> Bitboard {
        self.pieces[color.index()][piece_type.index()]
    }

    //Occupancy by color
    pub fn get_occupancy(&self, color: Color) -> Bitboard {
        match color {
            Color::White => self.white_occupancy,
            Color::Black => self.black_occupancy,
        }
    }
    //Full Occupancy
    pub fn get_full_occupancy(&self) -> Bitboard {
        self.occupancy
    }

    // ---------------------------------------------------------------------------
    // Board State Checkers
    // ---------------------------------------------------------------------------

    //Confirm provided bitboard is occupied
    pub fn is_occupied(&self, squares: &Bitboard) -> bool {
        self.occupancy.and(squares)
    }

    //Confirm if there is check
    pub fn is_check(&self, color: Color) -> bool {
        !self.get_checkers(color).is_empty()
    }

    //Insufficiant material
    pub fn is_insufficiant_material(&self) -> bool {
        //Number of pawns on the board
        let pawns: Bitboard = self.get_piece_bitboard_bytype(Piece::Pawn);
        //If pawn on the board, then it's not insufficiant material
        if pawns.count_pieces() > 0 {
            return false;
        }
        //Material in pawns
        let material: u8 = self.white_material + self.black_material;
        //K v K
        //K + B v K
        //K + N v K
        if material <= 3u8 {
            return true;
        }
        //Two Bishops on same color and Kings special case
        let white_bishops: Bitboard = self.get_piece_bitboard(Color::White, Piece::Bishop);
        let black_bishops: Bitboard = self.get_piece_bitboard(Color::Black, Piece::Bishop);
        //K + B v K + B on same color
        if material == 6u8 && white_bishops.on_same_square_color(&black_bishops) {
            return true;
        }
        //Return
        false
    }

    // ---------------------------------------------------------------------------
    // Board Manipulation
    // ---------------------------------------------------------------------------

    //Adds piece to the board and update metadata
    pub fn add_piece(&mut self, color: Color, piece_type: Piece, square: Bitboard) {
        //Change Board
        self.pieces[color.index()][piece_type.index()] += square;
        //Update Occupancy
        match color {
            Color::White => self.white_occupancy += square,
            Color::Black => self.black_occupancy += square,
        }
        self.occupancy += square;
        //Update Mailbox
        self.mailbox[square.index()] = (color, piece_type);
        //Update Material
        match color {
            Color::White => self.white_material += piece_type.material(),
            Color::Black => self.black_material += piece_type.material(),
        }
    }

    //Clear piece from the board and update metadata
    pub fn clear_piece(&mut self, color: Color, piece_type: Piece, square: Bitboard) {
        //Change Pieces
        self.pieces[color.index()][piece_type.index()] -= square;
        //Update Occupancy
        match color {
            Color::White => self.white_occupancy -= square,
            Color::Black => self.black_occupancy -= square,
        }
        self.occupancy -= square;
        //Update Mailbox
        self.mailbox[square.index()] = (Color::White, Piece::None);
        //Update Material
        match color {
            Color::White => self.white_material -= piece_type.material(),
            Color::Black => self.black_material -= piece_type.material(),
        }
    }
    //Move pieces on Board
    pub fn move_piece(&mut self, color: Color, piece_type: Piece, from: Bitboard, to: Bitboard) {
        //Remove from old position
        self.clear_piece(color, piece_type, from);
        //Append to new position
        self.add_piece(color, piece_type, to);
    }

    // ---------------------------------------------------------------------------
    // Pinning and Check (GET)
    // ---------------------------------------------------------------------------

    //Get all pieces producing checks
    fn get_checkers(&self, color: Color) -> Bitboard {
        let king_position = self.get_piece_bitboard(color, Piece::King);
        let enemy_color = !color;
        let mut checkers = Bitboard::EMPTY;

        //Pawns
        for pawn_position in self.get_piece_bitboard(enemy_color, Piece::Pawn) {
            if pawns_attack(pawn_position, enemy_color).and(&king_position) {
                checkers += pawn_position;
            }
        }
        //Rook Queen
        checkers += rook_attack(king_position, self.occupancy)
            & (self.get_piece_bitboard(enemy_color, Piece::Rook)
                + self.get_piece_bitboard(enemy_color, Piece::Queen));
        //Bishop Queen
        checkers += bishop_attack(king_position, self.occupancy)
            & (self.get_piece_bitboard(enemy_color, Piece::Bishop)
                + self.get_piece_bitboard(enemy_color, Piece::Queen));
        //Knight
        checkers +=
            knight_attack(king_position) & self.get_piece_bitboard(enemy_color, Piece::Knight);

        //Return
        checkers
    }

    //Get all squares that are under check
    pub fn get_checked_bitboard(&self, color: Color) -> Bitboard {
        let mut attacked_squares: Bitboard = Bitboard::EMPTY;
        //Occupancy without king - Rook, Bishop and Queen attack behind the King also
        let occupancy_without_king = self.occupancy - self.get_piece_bitboard(!color, Piece::King);

        //Iterate through all piece types
        for piece in Piece::ALL {
            //Iterate through all pieces
            for piece_position in self.get_piece_bitboard(color, piece) {
                attacked_squares += match piece {
                    Piece::Pawn => pawns_attack(piece_position, color),
                    Piece::Rook => rook_attack(piece_position, occupancy_without_king),
                    Piece::Knight => knight_attack(piece_position),
                    Piece::Bishop => bishop_attack(piece_position, occupancy_without_king),
                    Piece::Queen => queen_attack(piece_position, occupancy_without_king),
                    Piece::King => king_attack(piece_position),
                    _ => continue,
                }
            }
        }

        //Return
        attacked_squares
    }

    //Get is_check and Checkrays
    pub fn get_check_info(&self, color: Color, king_position: Bitboard) -> (bool, Bitboard) {
        //Checkers position on the board
        let checkers = self.get_checkers(color);

        //If no check return FULL (Check rays function as Bound on result)
        if checkers.is_empty() {
            return (false, Bitboard::FULL);
        }

        //If more than one checker return EMPTY
        if checkers.count_pieces() > 1 {
            return (true, Bitboard::EMPTY);
        }

        //If only one checker
        //Checker Type
        let piece_type = self.piece_at_index(checkers.index()).unwrap();
        //Checker Ray
        let ray = match piece_type {
            //Getting check ray for sliding pieces, other pieces have no ray
            Piece::Rook | Piece::Bishop | Piece::Queen => {
                self.get_check_ray(king_position, piece_type, checkers)
            }
            //In other cases the ray is just the checker position
            //Moving a King or capture is only solution, Pawn and Knight can't be blocked
            _ => checkers,
        };

        //Return
        (true, ray)
    }

    //Get check ray
    //It's used to determine can check be stoped by other pieces
    //Check can be stopped by capture or by blocking the check ray
    //Only sliding pieces have a ray
    fn get_check_ray(
        &self,
        king_position: Bitboard,
        piece_type: Piece,
        checker_position: Bitboard, //Single Checker Position
    ) -> Bitboard {
        //Determine Ray
        let ray = match piece_type {
            //File check
            Piece::Rook | Piece::Queen if king_position.and(&checker_position.get_file()) => {
                checker_position.get_file()
            }
            //Rank check
            Piece::Rook | Piece::Queen if king_position.and(&checker_position.get_rank()) => {
                checker_position.get_rank()
            }
            //Diagonal check
            Piece::Bishop | Piece::Queen if king_position.and(&checker_position.get_diagonal()) => {
                checker_position.get_diagonal()
            }
            //Anti-Diagonal check
            Piece::Bishop | Piece::Queen
                if king_position.and(&checker_position.get_anti_diagonal()) =>
            {
                checker_position.get_anti_diagonal()
            }
            //This is basically unreachable, but it's needed to satisfy the compiler
            _ => return Bitboard::EMPTY,
        };

        //Calculate mask between King and Checker that's on the ray
        let between = Bitboard::mask_between(&king_position, &checker_position) & ray;

        //Return
        //Between sqares can be blocked
        //Checker square can be captured
        between + checker_position
    }

    // ---------------------------------------------------------------------------
    // Pinrays
    // ---------------------------------------------------------------------------
    pub fn get_pin_rays(&self, color: Color, king_position: Bitboard) -> [Bitboard; 64] {
        //Pinner Position
        let enemy_queen = self.get_piece_bitboard(!color, Piece::Queen);
        let rook_queen_positions = self.get_piece_bitboard(!color, Piece::Rook) + enemy_queen;
        let bishop_queen_positions = self.get_piece_bitboard(!color, Piece::Bishop) + enemy_queen;

        //If no rooks, bishops or queens, then there are no pins
        if rook_queen_positions.is_empty() && bishop_queen_positions.is_empty() {
            return [Bitboard::EMPTY; 64];
        }

        //Occupancy
        let friendly_occupancy_no_king = self.get_occupancy(color) - king_position;
        let xray_occupancy = self.occupancy - friendly_occupancy_no_king;
        //Return value
        let mut pin_rays = [Bitboard::EMPTY; 64];
        let rook_bishop_rays = [
            (
                Piece::Rook,
                //If no rooks or queens, then there are no rook rays
                if rook_queen_positions.is_empty() {
                    Bitboard::EMPTY
                } else {
                    rook_attack(king_position, xray_occupancy) & rook_queen_positions
                },
            ),
            (
                Piece::Bishop,
                //If no bishops or queens, then there are no bishop rays
                if bishop_queen_positions.is_empty() {
                    Bitboard::EMPTY
                } else {
                    bishop_attack(king_position, xray_occupancy) & bishop_queen_positions
                },
            ),
        ];

        //Iterate rays
        for (piece, slider_positions) in rook_bishop_rays {
            //Iterate through all slider positions
            for slider_position in slider_positions {
                //Check ray between King and Slider
                let ray = self.get_check_ray(king_position, piece, slider_position);
                //Pieces between King and Checker
                let blockers = ray & friendly_occupancy_no_king;
                //If only one piece between King and Slider and it's friendly, then it's pinned
                if blockers.count_pieces() == 1 {
                    pin_rays[blockers.index()] = ray;
                }
            }
        }

        pin_rays
    }
}
#[cfg(test)]
mod tests {
    use super::Board;
    use crate::types::bitboard::Bitboard;
    use crate::types::{Color, Piece};

    #[test]
    fn mailbox_and_cached_metadata_follow_piece_moves() {
        let mut board = Board::from_fen("4k3/8/8/8/8/8/8/R3K3");
        let from = Bitboard::from_algebra("a1");
        let to = Bitboard::from_algebra("a2");

        board.move_piece(Color::White, Piece::Rook, from, to);

        assert_eq!(board.piece_and_color_at_index(from.index()), None);
        assert_eq!(
            board.piece_and_color_at_index(to.index()),
            Some((Color::White, Piece::Rook))
        );
    }

    #[test]
    fn fen_parser_accepts_an_empty_final_rank() {
        let board = Board::from_fen("4k3/8/8/8/8/8/8/8");

        assert_eq!(board.get_full_occupancy().count_pieces(), 1);
        assert_eq!(
            board.piece_at_index(Bitboard::from_algebra("e8").index()),
            Some(Piece::King)
        );
    }
}
