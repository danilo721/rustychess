// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::board::Board;
use crate::engine::lut::{ALL_CASTLE_OCCUPANCY_RAYS, ALL_CASTLE_POSITIONS, ALL_CASTLE_RAYS};
use crate::engine::movegen::{bishop, king, knight, pawns, queen, rook};
use crate::types::{Bitboard, CastleFlags, Castling, Color, Move, MoveList, Piece};

// ---------------------------------------------------------------------------
// Position Object
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Position {
    pub(crate) board: Board,
    pub(crate) player_on_move: Color,
    en_passant: Bitboard,
    pub(crate) castle: Castling,
    pub(crate) halfmove_clock: u16,
    pub(crate) full_move: u16,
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
        let king_position = self.board.get_piece_bitboard(color, Piece::King);

        //Check rays
        // With double check the ray is empty, so ordinary non-king replies are
        // rejected; king moves and en-passant candidates get separate safety checks.
        let (in_check, check_ray) = self.board.get_check_info(color, king_position);
        let attacked_squares: Bitboard = self.board.get_checked_bitboard(!color);
        let pin_rays = self.board.get_pin_rays(color, king_position);

        //Iterate all Pieces
        for piece in Piece::ALL {
            //Iterate all Piece Placement
            for piece_position in self.board.get_piece_bitboard(color, piece) {
                //If no pieces, skip
                if piece_position.is_empty() {
                    continue;
                }

                //Get All Legal Destinations
                let all_legal_destinations: Bitboard = match piece {
                    // Keep pawn destinations unbounded here: en passant can capture
                    // a checking pawn even when its destination is outside check_ray.
                    Piece::Pawn => pawns(piece_position, occupancy, enemy_occupancy, color),
                    Piece::Rook => rook(piece_position, occupancy, my_occupancy, check_ray),
                    Piece::Knight => knight(piece_position, my_occupancy, check_ray),
                    Piece::Bishop => bishop(piece_position, occupancy, my_occupancy, check_ray),
                    Piece::Queen => queen(piece_position, occupancy, my_occupancy, check_ray),
                    Piece::King => king(my_occupancy, attacked_squares, piece_position),
                    _ => continue,
                };

                //If no legal moves, skip
                if all_legal_destinations.is_empty() {
                    continue;
                }

                //Single out a pin ray
                let pin_ray = pin_rays[piece_position.index()];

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
                    // Pin Ray Bound
                    // A pinned piece must stay on the line between its king and the
                    // attacking slider. En passant was checked by board simulation above.
                    if piece != Piece::King
                        && !is_en_passant
                        && !pin_ray.is_empty()
                        && !legal_destination.and(&pin_ray)
                    {
                        continue;
                    }
                    //Promotion Handling
                    if piece == Piece::Pawn && legal_destination.and(&promotion_rank) {
                        for promotion in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                            moves.add(Move::new_promotion(
                                piece_position,
                                legal_destination,
                                promotion,
                            ));
                        }
                    } else {
                        //Add moves as legal
                        moves.add(Move::new(piece_position, legal_destination));
                    }
                }
            }
        }

        //TODO Review
        //Castle
        // Castling requires clear path squares and a king that neither
        // starts in check nor crosses/lands on an attacked square.
        for flag in CastleFlags::ALL[color.index()] {
            //Squares between king and rooks
            let castle_ray = ALL_CASTLE_RAYS[flag.index()];
            //King and rook squares
            let occupancy_ray = ALL_CASTLE_OCCUPANCY_RAYS[flag.index()];
            let (king_start, rook_start) = match flag {
                CastleFlags::WhiteKingSide => (Bitboard::from_index(3), Bitboard::from_index(0)),
                CastleFlags::WhiteQueenSide => (Bitboard::from_index(3), Bitboard::from_index(7)),
                CastleFlags::BlackKingSide => (Bitboard::from_index(59), Bitboard::from_index(56)),
                CastleFlags::BlackQueenSide => (Bitboard::from_index(59), Bitboard::from_index(63)),
            };
            if self.castle.check_flag(flag)
                && king_position == king_start
                && self
                    .board
                    .get_piece_bitboard(color, Piece::Rook)
                    .and(&rook_start)
                && !in_check
                && !occupancy.and_u64(occupancy_ray)
                && !attacked_squares.and_u64(castle_ray)
            {
                moves.add(Move::new(
                    king_position,
                    Bitboard::from_u64(ALL_CASTLE_POSITIONS[flag.index()]),
                ));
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
