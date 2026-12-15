// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::bitboard::Bitboard;
use crate::engine::board::Board;
use crate::engine::lut::{ALL_CASTLE_OCCUPANCY_RAYS, ALL_CASTLE_POSITIONS, ALL_CASTLE_RAYS};
use crate::engine::movegen::{bishop, king, knight, pawns, queen, rook};
use crate::engine::types::{CastleFlags, Castling, Color, Move, MoveList, Piece};

// ---------------------------------------------------------------------------
// Position Object
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Position {
    board: Board,
    player_on_move: Color,
    en_passant: Bitboard,
    castle: Castling,
    halfmove_clock: u16,
    full_move: u16,
}

// ---------------------------------------------------------------------------
// Position Object Methods
// ---------------------------------------------------------------------------

impl Position {
    // Empty Instance
    pub const EMPTY: Position = Position {
        board: Board::EMPTY,
        player_on_move: Color::White,
        en_passant: Bitboard::EMPTY,
        castle: Castling::EMPTY,
        halfmove_clock: 0,
        full_move: 1,
    };

    // ---------------------------------------------------------------------------
    // Position Start Constructor
    // ---------------------------------------------------------------------------

    // Starting Game Position
    pub fn new() -> Position {
        Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
    }

    // ---------------------------------------------------------------------------
    // FEN Parsing
    // //TODO #Should handle ERROR Input
    // ---------------------------------------------------------------------------

    pub fn from_fen(fen: &str) -> Position {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() != 6 {
            //#Error Case - Invalid FEN
        }
        //New empty position
        let mut new_position: Position = Position::EMPTY;

        //Piece distribution
        let ranks: Vec<&str> = fields[0].split('/').collect();
        if ranks.len() != 8 {
            //#Error Case - Invalid Piece distribution
        }
        new_position.board = Board::from_fen(fields[0]);

        //Player on move
        new_position.set_player_on_move_from_fen(fields[1]);

        //Casteling
        new_position.set_casteling_from_fen(fields[2]);

        //En Passant
        new_position.set_enpassant_from_fen(fields[3]);

        //Moves Counter
        new_position.halfmove_clock = fields[4].parse::<u16>().unwrap_or(0);
        new_position.full_move = fields[5].parse::<u16>().unwrap_or(1);

        //Return
        new_position
    }

    fn set_player_on_move_from_fen(&mut self, fen_field: &str) {
        self.player_on_move = match fen_field {
            "w" => Color::White,
            "b" => Color::Black,
            _ => Color::White, //#Error Case - Invalid Piece distribution
        };
    }

    fn set_casteling_from_fen(&mut self, fen_field: &str) {
        if fen_field == "-" {
            return;
        }
        for castle_flag in fen_field.chars() {
            match castle_flag {
                'K' => self.castle.add(CastleFlags::WhiteKingSide),
                'Q' => self.castle.add(CastleFlags::WhiteQueenSide),
                'k' => self.castle.add(CastleFlags::BlackKingSide),
                'q' => self.castle.add(CastleFlags::BlackQueenSide),
                _ => print!("Error"), //#Error Case - Invalid Castle value
            }
        }
    }

    fn set_enpassant_from_fen(&mut self, fen_field: &str) {
        if fen_field == "-" {
            return;
        }
        if fen_field.len() != 2 {
            //#Error Case - Invalid En Passant in FEN
        }
        self.en_passant = Bitboard::from_algebra(fen_field);
    }

    // ---------------------------------------------------------------------------
    // Position State Checks
    // ---------------------------------------------------------------------------
    //Check
    pub fn is_check(&self) -> bool {
        self.board.is_check(self.player_on_move)
    }
    //Fifty moves rules
    pub fn is_moves_without_event(&self) -> bool {
        // The FIDE fifty-move rule is reached after 100 half-moves.
        self.halfmove_clock >= 100
    }
    //Insufficiant material
    pub fn is_insufficiant_material(&self) -> bool {
        self.board.is_insufficiant_material(Color::White)
            && self.board.is_insufficiant_material(Color::Black)
    }
    // ---------------------------------------------------------------------------
    // Get All Legal Moves
    // ---------------------------------------------------------------------------

    //Add all Piece Moves to list
    pub fn generate_moves(&self, moves: &mut MoveList) {
        // Reuse the caller's list; Position clones therefore don't copy move storage.
        moves.clear();

        //Calculation data
        let color: Color = self.player_on_move;
        let enemy_occupancy: Bitboard = self.board.get_occupancy(!color) + self.en_passant; // Treat the en-passant target as capturable even though it is empty on the board.
        let my_occupancy: Bitboard = self.board.get_occupancy(color);
        let occupancy: Bitboard = self.board.get_full_occupancy();
        let promotion_rank = match color {
            Color::White => Bitboard::rank(7),
            Color::Black => Bitboard::rank(0),
        };

        //Check rays
        // With double check the ray is empty, so ordinary non-king replies are
        // rejected; king moves and en-passant candidates get separate safety checks.
        let (checkers, check_ray) = self.board.get_check_info(color);
        let in_check = !checkers.is_empty();
        let attacked_squares: Bitboard = self.board.get_checked_bitboard(!color);
        let pin_rays = self.board.get_pin_rays(color);

        //Iterate all Pieces
        for piece in Piece::ALL {
            //Iterate all Piece Placement
            for piece_position in self.board.get_piece_bitboard(color, piece) {
                //If no pieces, skip
                if piece_position.is_empty() {
                    continue;
                }
                //Single out a pin ray
                let pin_ray = pin_rays[piece_position.index()];

                //Get All Legal Destinations
                let all_legal_destinations: Bitboard = match piece {
                    // Keep pawn destinations unbounded here: en passant can capture
                    // a checking pawn even when its destination is outside check_ray.
                    Piece::Pawn => pawns(
                        piece_position,
                        occupancy,
                        enemy_occupancy,
                        color,
                        Bitboard::FULL,
                    ),
                    Piece::Rook => rook(piece_position, occupancy, my_occupancy, check_ray),
                    Piece::Knight => knight(piece_position, my_occupancy, check_ray),
                    Piece::Bishop => bishop(piece_position, occupancy, my_occupancy, check_ray),
                    Piece::Queen => queen(piece_position, occupancy, my_occupancy, check_ray),
                    Piece::King => king(my_occupancy, attacked_squares, piece_position),
                    _ => continue,
                };

                //Castle
                if piece == Piece::King {
                    // Castling requires clear path squares and a king that neither
                    // starts in check nor crosses/lands on an attacked square.
                    for flag in CastleFlags::ALL[color.index()] {
                        //Squares between king and rooks
                        let castle_ray = ALL_CASTLE_RAYS[flag.index()];
                        //King and rook squares
                        let occupancy_ray = ALL_CASTLE_OCCUPANCY_RAYS[flag.index()];
                        let (king_start, rook_start) = match flag {
                            CastleFlags::WhiteKingSide => {
                                (Bitboard::from_index(3), Bitboard::from_index(0))
                            }
                            CastleFlags::WhiteQueenSide => {
                                (Bitboard::from_index(3), Bitboard::from_index(7))
                            }
                            CastleFlags::BlackKingSide => {
                                (Bitboard::from_index(59), Bitboard::from_index(56))
                            }
                            CastleFlags::BlackQueenSide => {
                                (Bitboard::from_index(59), Bitboard::from_index(63))
                            }
                        };
                        if self.castle.check_flag(flag)
                            && piece_position == king_start
                            && self
                                .board
                                .get_piece_bitboard(color, Piece::Rook)
                                .and(&rook_start)
                            && !in_check
                            && !occupancy.and_u64(occupancy_ray)
                            && !attacked_squares.and_u64(castle_ray)
                        {
                            moves.add(Move::new(
                                piece_position,
                                Bitboard::from_u64(ALL_CASTLE_POSITIONS[flag.index()]),
                            ));
                        }
                    }
                }

                //If no legal moves, skip
                if all_legal_destinations.is_empty() {
                    continue;
                }

                //Iterate all Legal Destinations
                for legal_destination in all_legal_destinations {
                    //Is this move en passant
                    let is_en_passant =
                        piece == Piece::Pawn && legal_destination == self.en_passant;
                    // Special En Passant Case Legality
                    if is_en_passant
                        && !self.is_en_passant_legal(color, piece_position, legal_destination)
                    {
                        continue;
                    }
                    // Check Ray Bound
                    if piece != Piece::King && !is_en_passant && !check_ray.and(&legal_destination)
                    {
                        continue;
                    }
                    // Pin Ray
                    // A pinned piece must stay on the line between its king and the
                    // attacking slider. En passant was checked by board simulation above.
                    if piece != Piece::King
                        && !is_en_passant
                        && pin_ray.is_some_and(|ray| !legal_destination.and(&ray))
                    {
                        continue;
                    }
                    //Add moves as legal
                    if piece == Piece::Pawn && legal_destination.and(&promotion_rank) {
                        for promotion in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                            moves.add(Move::new_promotion(
                                piece_position,
                                legal_destination,
                                promotion,
                            ));
                        }
                    } else {
                        moves.add(Move::new(piece_position, legal_destination));
                    }
                }
            }
        }
    }

    //Checking the legality of En Passant
    fn is_en_passant_legal(&self, color: Color, from: Bitboard, to: Bitboard) -> bool {
        let captured_pawn_offset = match color {
            Color::White => -8,
            Color::Black => 8,
        };
        let captured_pawn = to.get_shifted(captured_pawn_offset);

        // En passant removes a pawn from a square other than the destination, so
        // ordinary pin and check-ray masks cannot reliably test discovered checks.
        let mut board = self.board.clone();
        board.clear_piece(color, Piece::Pawn, from);
        board.clear_piece(!color, Piece::Pawn, captured_pawn);
        board.add_piece(color, Piece::Pawn, to);

        !board.is_check(color)
    }

    // ---------------------------------------------------------------------------
    // Perform Moves
    // ---------------------------------------------------------------------------

    // The caller must pass a move generated for this position. Search and Game
    // validate once, then use this method to avoid regenerating moves per node.
    pub fn make_move(&mut self, mv: Move) {
        // Keep the old target long enough to recognize an en-passant capture.
        let previous_en_passant = self.en_passant;
        let from = mv.from();
        let to = mv.to();
        let piece_color = self.player_on_move;
        let piece_type = self
            .board
            .piece_at_index(mv.from_index())
            .expect("generated move must have a piece on its source square");
        let enemy_piece_type = self.board.piece_at_index(mv.to_index());
        let is_en_passant_capture =
            piece_type == Piece::Pawn && previous_en_passant == to && enemy_piece_type.is_none();
        // En passant has no piece on its destination, but still resets the clock as a capture.
        let is_capture = enemy_piece_type.is_some() || is_en_passant_capture;

        if let Some(Piece::Rook) = enemy_piece_type {
            self.remove_castling_right_for_rook(!piece_color, mv.to_index());
        }
        if let Some(enemy_piece) = enemy_piece_type {
            self.board.clear_piece(!piece_color, enemy_piece, to);
        }

        self.en_passant = Bitboard::EMPTY;
        if piece_type == Piece::Pawn {
            let (en_passant_capture_offset, pawn_forward_offset) = match piece_color {
                Color::White => (-8, 8),
                Color::Black => (8, -8),
            };
            let last_rank = match piece_color {
                Color::White => Bitboard::rank(7),
                Color::Black => Bitboard::rank(0),
            };

            if is_en_passant_capture {
                self.board.clear_piece(
                    !piece_color,
                    Piece::Pawn,
                    to.get_shifted(en_passant_capture_offset),
                );
            }

            if to.get_rank() == last_rank {
                let promotion = mv.promotion().unwrap_or(Piece::Queen);
                self.board.clear_piece(piece_color, Piece::Pawn, from);
                self.board.add_piece(piece_color, promotion, to);
            } else {
                self.board.move_piece(piece_color, Piece::Pawn, from, to);
            }

            if to.get_rank() != last_rank && to == from.get_shifted(pawn_forward_offset * 2) {
                self.en_passant = from.get_shifted(pawn_forward_offset);
            }
        } else {
            if piece_type == Piece::Rook {
                self.remove_castling_right_for_rook(piece_color, mv.from_index());
            }

            if piece_type == Piece::King {
                let rook_move = match (piece_color, from.index(), to.index()) {
                    (Color::White, 3, 1) => Some((0, 2)),
                    (Color::White, 3, 5) => Some((7, 4)),
                    (Color::Black, 59, 57) => Some((56, 58)),
                    (Color::Black, 59, 61) => Some((63, 60)),
                    _ => None,
                };
                if let Some((rook_from, rook_to)) = rook_move {
                    self.board.move_piece(
                        piece_color,
                        Piece::Rook,
                        Bitboard::from_index(rook_from),
                        Bitboard::from_index(rook_to),
                    );
                }

                match piece_color {
                    Color::White => {
                        self.castle.remove(CastleFlags::WhiteKingSide);
                        self.castle.remove(CastleFlags::WhiteQueenSide);
                    }
                    Color::Black => {
                        self.castle.remove(CastleFlags::BlackKingSide);
                        self.castle.remove(CastleFlags::BlackQueenSide);
                    }
                }
            }

            self.board.move_piece(piece_color, piece_type, from, to);
        }

        if piece_type == Piece::Pawn || is_capture {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock = self.halfmove_clock.saturating_add(1);
        }
        // FEN's fullmove number advances after Black completes a move.
        if piece_color == Color::Black {
            self.full_move = self.full_move.saturating_add(1);
        }
        self.player_on_move = !piece_color;
    }

    //Remove Castle Rights
    fn remove_castling_right_for_rook(&mut self, color: Color, square: usize) {
        let flag = match (color, square) {
            (Color::White, 0) => Some(CastleFlags::WhiteKingSide),
            (Color::White, 7) => Some(CastleFlags::WhiteQueenSide),
            (Color::Black, 56) => Some(CastleFlags::BlackKingSide),
            (Color::Black, 63) => Some(CastleFlags::BlackQueenSide),
            _ => None,
        };
        if let Some(flag) = flag {
            self.castle.remove(flag);
        }
    }

    //Undo Move# TODO

    // ---------------------------------------------------------------------------
    // Print Board
    // ---------------------------------------------------------------------------
    pub fn print_board(&self) {
        for rank in (1..=8).rev() {
            print!(" {rank} |");

            for file in (0..8).rev() {
                let index = (rank - 1) * 8 + file;
                match self.board.piece_and_color_at_index(index) {
                    Some((Color::White, Piece::Pawn)) => print!(" P "),
                    Some((Color::White, Piece::Rook)) => print!(" R "),
                    Some((Color::White, Piece::Knight)) => print!(" N "),
                    Some((Color::White, Piece::Bishop)) => print!(" B "),
                    Some((Color::White, Piece::Queen)) => print!(" Q "),
                    Some((Color::White, Piece::King)) => print!(" K "),
                    Some((Color::Black, Piece::Pawn)) => print!(" p "),
                    Some((Color::Black, Piece::Rook)) => print!(" r "),
                    Some((Color::Black, Piece::Knight)) => print!(" n "),
                    Some((Color::Black, Piece::Bishop)) => print!(" b "),
                    Some((Color::Black, Piece::Queen)) => print!(" q "),
                    Some((Color::Black, Piece::King)) => print!(" k "),
                    None => print!("   "),
                    _ => print!("   "),
                }
                print!("|");
            }
            println!();
            println!("    --------------------------------");
        }

        println!("     a   b   c   d   e   f   g   h  ");
    }
}

#[cfg(test)]
mod tests {
    use super::Position;
    use crate::engine::bitboard::Bitboard;
    use crate::engine::types::{CastleFlags, Color, MoveList, Piece};

    fn legal_moves(position: &Position) -> MoveList {
        let mut moves = MoveList::EMPTY;
        position.generate_moves(&mut moves);
        moves
    }

    #[test]
    fn generates_and_applies_each_promotion_choice() {
        let position = Position::from_fen("k7/6P1/8/8/8/8/8/7K w - - 0 1");
        let from = Bitboard::from_algebra("g7");
        let to = Bitboard::from_algebra("g8");
        let moves = legal_moves(&position);

        for promotion in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
            let mv = moves
                .iter()
                .copied()
                .find(|mv| mv.from() == from && mv.to() == to && mv.promotion() == Some(promotion))
                .unwrap();
            let mut next = position.clone();
            next.make_move(mv);

            assert!(
                next.board
                    .get_piece_bitboard(Color::White, promotion)
                    .and(&to)
            );
        }
    }

    #[test]
    fn capturing_a_rook_on_its_home_square_removes_its_castling_right() {
        let mut position = Position::from_fen("4k2r/8/8/8/8/8/8/4K2R w k - 0 1");
        let mv = legal_moves(&position)
            .iter()
            .copied()
            .find(|mv| {
                mv.from() == Bitboard::from_algebra("h1") && mv.to() == Bitboard::from_algebra("h8")
            })
            .unwrap();

        position.make_move(mv);

        assert!(!position.castle.check_flag(CastleFlags::BlackKingSide));
    }

    #[test]
    fn diagonal_king_move_to_castling_destination_does_not_move_a_rook() {
        let mut position = Position::from_fen("8/8/8/KP5r/1R3p2/8/4P1Pk/8 b - - 0 1");
        let from = Bitboard::from_algebra("h2");
        let to = Bitboard::from_algebra("g1");
        let mv = legal_moves(&position)
            .iter()
            .copied()
            .find(|mv| mv.from() == from && mv.to() == to)
            .unwrap();

        position.make_move(mv);

        assert!(
            position
                .board
                .get_piece_bitboard(Color::Black, Piece::King)
                .and(&to)
        );
    }

    #[test]
    fn pinned_piece_cannot_move_to_another_pieces_pin_ray() {
        let position =
            Position::from_fen("r4k1r/p1ppqpb1/b3pQpB/3PN3/1p2P3/2N4p/PPP1BPPP/R3K2R b kq - 0 1");
        let moves = legal_moves(&position);

        assert!(!moves.iter().any(|mv| {
            mv.from() == Bitboard::from_algebra("g7") && mv.to() == Bitboard::from_algebra("f6")
        }));
    }

    #[test]
    fn rejects_en_passant_captures_that_expose_the_king_to_a_rook() {
        let fen = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";

        for (push_from, push_to, capture_from, capture_to) in
            [("e2", "e4", "f4", "e3"), ("g2", "g4", "f4", "g3")]
        {
            let mut position = Position::from_fen(fen);
            let push = legal_moves(&position)
                .iter()
                .copied()
                .find(|mv| {
                    mv.from() == Bitboard::from_algebra(push_from)
                        && mv.to() == Bitboard::from_algebra(push_to)
                })
                .unwrap();
            position.make_move(push);

            assert!(!legal_moves(&position).iter().any(|mv| {
                mv.from() == Bitboard::from_algebra(capture_from)
                    && mv.to() == Bitboard::from_algebra(capture_to)
            }));
        }
    }

    #[test]
    fn double_check_allows_only_king_moves() {
        let position = Position::from_fen("4r2k/8/8/8/8/5n2/6P1/4K3 w - - 0 1");
        let moves = legal_moves(&position);
        let king_square = Bitboard::from_algebra("e1");

        assert!(position.board.is_check(position.player_on_move));
        assert!(!moves.is_empty());
        assert!(moves.iter().all(|mv| mv.from() == king_square));
        assert!(!moves.iter().any(|mv| {
            mv.from() == Bitboard::from_algebra("g2") && mv.to() == Bitboard::from_algebra("f3")
        }));
    }

    #[test]
    fn en_passant_can_capture_a_pawn_giving_check() {
        let position = Position::from_fen("4k3/8/8/3pP3/4K3/8/8/8 w - d6 0 1");
        let moves = legal_moves(&position);
        let en_passant = moves.iter().find(|mv| {
            mv.from() == Bitboard::from_algebra("e5") && mv.to() == Bitboard::from_algebra("d6")
        });

        assert!(position.board.is_check(position.player_on_move));
        assert!(en_passant.is_some());
    }

    #[test]
    fn halfmove_clock_uses_fen_value_and_resets_after_pawn_moves() {
        let mut position = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 99 50");
        let push = legal_moves(&position)
            .iter()
            .copied()
            .find(|mv| {
                mv.from() == Bitboard::from_algebra("e2") && mv.to() == Bitboard::from_algebra("e3")
            })
            .unwrap();

        position.make_move(push);

        assert_eq!(position.halfmove_clock, 0);
        assert!(!position.is_moves_without_event());
        assert_eq!(position.full_move, 50);
    }

    #[test]
    fn hundred_halfmoves_trigger_the_fifty_move_rule_without_overflow() {
        let mut position = Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 300 256");

        assert!(position.is_moves_without_event());
        assert_eq!(position.halfmove_clock, 300);
        assert_eq!(position.full_move, 256);

        let move_king = legal_moves(&position)
            .iter()
            .copied()
            .find(|mv| {
                mv.from() == Bitboard::from_algebra("e1") && mv.to() == Bitboard::from_algebra("e2")
            })
            .unwrap();
        position.make_move(move_king);

        assert_eq!(position.halfmove_clock, 301);
        assert_eq!(position.full_move, 256);

        let black_move = legal_moves(&position)
            .iter()
            .copied()
            .find(|mv| {
                mv.from() == Bitboard::from_algebra("e8") && mv.to() == Bitboard::from_algebra("d8")
            })
            .unwrap();
        position.make_move(black_move);

        assert_eq!(position.halfmove_clock, 302);
        assert_eq!(position.full_move, 257);
    }
}
