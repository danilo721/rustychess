// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::board::Board;
use crate::engine::movegen::{bishop, king, knight, pawns, queen, rook};
use crate::types::{Bitboard, CastleFlags, Castling, Color, Move, MoveList, Piece};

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
    // FEN Parsing
    // ---------------------------------------------------------------------------

    pub fn from_fen(fen: &str) -> Position {
        // Split FEN into fields and create a new Position instance
        let fields: Vec<&str> = fen.split_whitespace().collect();
        let mut new_position: Position = Position::EMPTY;

        //Piece distribution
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
        self.board.is_insufficiant_material()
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
                    //TODO Review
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

                    //New move
                    let mut mv = Move::new(piece_position, legal_destination, 0u16);

                    //Add en passant move
                    if is_en_passant {
                        moves.add(Move::new(
                            piece_position,
                            legal_destination,
                            Move::EN_PASSANT,
                        ));
                        continue;
                    }

                    //If move is a capture
                    if self.board.is_occupied(&legal_destination) {
                        mv.add_capture();
                    }

                    //Promotion moves
                    if piece == Piece::Pawn && legal_destination.and(&promotion_rank) {
                        for promotion in [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight] {
                            mv.add_promotion(promotion);
                            moves.add(mv);
                        }
                        continue;
                    }

                    //Add classic move as legal
                    moves.add(mv);
                }
            }
        }

        //If in check skip castle moves
        if in_check {
            return;
        }

        //Castle
        for flag in CastleFlags::ALL[color.index()] {
            //If this castle move is available in FEN
            if self.castle.check_flag(flag)
                //If ray between king and rook is empty
                && !flag.check_occupancy_ray(&occupancy)
                //If square king has to move throught is without check
                && !flag.check_checks_ray(&attacked_squares)
            {
                //Add move
                moves.add(Move::new(
                    king_position,
                    Bitboard::from_index(flag.king_destination()),
                    Move::CASTLE,
                ));
            }
        }
    }

    //TODO Review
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
        board.clear_piece(!color, Piece::Pawn, captured_pawn);
        board.move_piece(color, Piece::Pawn, from, to);

        !board.is_check(color)
    }

    // ---------------------------------------------------------------------------
    // Perform Moves //TODO Review
    // ---------------------------------------------------------------------------

    // The caller must pass a move generated for this position. Search and Game
    // validate once, then use this method to avoid regenerating moves per node.
    pub fn make_move(&mut self, mv: Move) {
        //Move info
        let from = mv.from();
        let to = mv.to();
        let color = self.player_on_move;

        //Clear the en passant value
        self.en_passant = Bitboard::EMPTY;

        //Castle
        if mv.is_castle() {
            //Move King
            self.board.move_piece(color, Piece::King, from, to);
            //Move Rook
            let (rook_from, rook_to) = Self::get_rook_squares(color, to.index());
            self.board
                .move_piece(color, Piece::Rook, rook_from, rook_to);

            //Finsh the move
            Self::update_move_metadata(self, color, Piece::King);
            return;
        }

        //En Passant
        if mv.is_en_passant() {
            //Move Pawn
            self.board.move_piece(color, Piece::Pawn, from, to);
            //Clear the enemy pawn
            let offset = match color {
                Color::White => -8,
                Color::Black => 8,
            };
            self.board
                .clear_piece(!color, Piece::Pawn, to.get_shifted(offset));

            //Clear the En Passant
            self.en_passant = Bitboard::EMPTY;

            //Finsh the move
            Self::update_move_metadata(self, color, Piece::Pawn);
            return;
        }

        //Get Piece Type
        let piece_type = self.board.piece_at_index(mv.from_index()).unwrap();

        //Capture
        if mv.is_capture() {
            let enemy_piece_type = self.board.piece_at_index(mv.to_index()).unwrap();

            //The move is handeled in next step

            //Clear enemy piece
            self.board.clear_piece(!color, enemy_piece_type, to);

            //Reset halfmove clock
            self.halfmove_clock = 0;

            //If rook is captured remove rook castling rights
            if enemy_piece_type == Piece::Rook {
                self.castle
                    .remove_castling_right_for_rook(!color, to.index());
            }
        }

        //Get promotion type
        let promotion_type = mv.get_promotion_type();

        //Promotion
        if promotion_type != Piece::None {
            //Remove Pawn
            self.board.clear_piece(color, Piece::Pawn, from);
            //Append new piece
            self.board.add_piece(color, promotion_type, to);

            //Finsh the move
            Self::update_move_metadata(self, color, Piece::Pawn);
            return;
        }

        //Move Piece
        self.board.move_piece(color, piece_type, from, to);

        //If rook moves remove castle rights
        if piece_type == Piece::Rook {
            self.castle
                .remove_castling_right_for_rook(color, from.index());
        }

        //Set En Passant
        if piece_type == Piece::Pawn && to.index().abs_diff(from.index()) == 16 {
            let offset = match color {
                Color::White => 8,
                Color::Black => -8,
            };
            self.en_passant = from.get_shifted(offset);
        }

        Self::update_move_metadata(self, color, piece_type);
    }

    //Update the metadata after move
    fn update_move_metadata(&mut self, color: Color, piece_type: Piece) {
        //Rest or increment halfmove clock for 50 moves rule
        if piece_type == Piece::Pawn {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock = self.halfmove_clock.saturating_add(1);
        }
        //If king moves remove castle rights
        if piece_type == Piece::King {
            self.castle.remove_color_flags(color);
        }
        // FEN's fullmove number advances after Black completes a move.
        if color == Color::Black {
            self.full_move = self.full_move.saturating_add(1);
        }
        //Swith Player
        self.player_on_move = !color;
    }
    //Calculate Rook Square
    fn get_rook_squares(color: Color, king_to_index: usize) -> (Bitboard, Bitboard) {
        match (color, king_to_index) {
            (Color::White, 1) => (Bitboard::from_index(0), Bitboard::from_index(2)),
            (Color::White, 5) => (Bitboard::from_index(7), Bitboard::from_index(4)),
            (Color::Black, 57) => (Bitboard::from_index(56), Bitboard::from_index(58)),
            (Color::Black, 61) => (Bitboard::from_index(63), Bitboard::from_index(60)),
            _ => panic!("Invalid king destination for castling"),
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
