// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::bitboard::Bitboard;
use crate::engine::types::Color;

// ---------------------------------------------------------------------------
// PAWN MOVES
// ---------------------------------------------------------------------------
pub fn pawns_move(piece_position: Bitboard, occupancy: Bitboard, color: Color) -> Bitboard {
    // Direction of Pawn Movement and Start Rank Mask for double Move
    let (offset, _double_move_rank) = match color {
        Color::White => (8, Bitboard::rank(2)),
        Color::Black => (-8, Bitboard::rank(5)),
    };

    //Moves - Return value
    let mut mv: Bitboard = Bitboard::EMPTY;

    // Single Move
    mv += piece_position.get_shifted(offset);
    mv -= occupancy;
    /*
        // Double Move
        mv += (mv & double_move_rank).get_shifted(offset);
        mv -= occupancy;
    */
    //Return
    mv
}
pub fn pawns_attack(piece_position: Bitboard, color: Color) -> Bitboard {
    // Direction of Pawn Movement and Start Rank Mask for double Move
    let offset: (i8, i8) = match color {
        Color::White => (7, 9),
        Color::Black => (-9, -7),
    };
    //Moves - Return value
    let mut mv: Bitboard = Bitboard::EMPTY;

    //Filtering out H file pawn
    mv += (piece_position - Bitboard::file(0)).get_shifted(offset.0);

    //Filtering out A file pawn
    mv += (piece_position - Bitboard::file(7)).get_shifted(offset.1);

    //Return
    mv
}
// ---------------------------------------------------------------------------
// ROOK
// ---------------------------------------------------------------------------
pub fn rook_attack(piece_position: Bitboard, occupancy: Bitboard) -> Bitboard {
    //Calculate moves on ranks and files
    let rank_bb: Bitboard = bits_up_to_blocker(
        occupancy,
        piece_position,
        piece_position.get_rank() - piece_position,
    );
    let file_bb: Bitboard = bits_up_to_blocker(
        occupancy,
        piece_position,
        piece_position.get_file() - piece_position,
    );
    //Returns
    rank_bb + file_bb
}
pub fn rook(
    piece_position: Bitboard,
    occupancy: Bitboard,
    my_occupancy: Bitboard,
    bound: Bitboard,
) -> Bitboard {
    (rook_attack(piece_position, occupancy) - my_occupancy) & bound
}
// ---------------------------------------------------------------------------
// KNIGHT
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// BISHOP
// ---------------------------------------------------------------------------
pub fn bishop_attack(piece_position: Bitboard, occupancy: Bitboard) -> Bitboard {
    //Calculate moves on diagonals and anti diagonals
    let diagonal_bb: Bitboard = bits_up_to_blocker(
        occupancy,
        piece_position,
        piece_position.get_diagonal() - piece_position,
    );
    let anti_diagonal_bb: Bitboard = bits_up_to_blocker(
        occupancy,
        piece_position,
        piece_position.get_anti_diagonal() - piece_position,
    );
    //Returns
    diagonal_bb + anti_diagonal_bb
}
pub fn bishop(
    piece_position: Bitboard,
    occupancy: Bitboard,
    my_occupancy: Bitboard,
    bound: Bitboard,
) -> Bitboard {
    //test.print("BIshop Attack");
    (bishop_attack(piece_position, occupancy) - my_occupancy) & bound
}
// ---------------------------------------------------------------------------
// QUEEN
// ---------------------------------------------------------------------------
pub fn queen_attack(piece_position: Bitboard, occupancy: Bitboard) -> Bitboard {
    bishop_attack(piece_position, occupancy) + rook_attack(piece_position, occupancy)
}
pub fn queen(
    piece_position: Bitboard,
    occupancy: Bitboard,
    my_occupancy: Bitboard,
    bound: Bitboard,
) -> Bitboard {
    (queen_attack(piece_position, occupancy) - my_occupancy) & bound
}
// ---------------------------------------------------------------------------
// King
// ---------------------------------------------------------------------------
pub fn king_attack(piece_position: Bitboard) -> Bitboard {
    let index = piece_position.index();
    let rank = (index / 8) as i8;
    let file = (index % 8) as i8;
    let mut attacks = Bitboard::EMPTY;

    for rank_offset in -1i8..=1 {
        for file_offset in -1i8..=1 {
            if rank_offset == 0 && file_offset == 0 {
                continue;
            }

            let target_rank = rank + rank_offset;
            let target_file = file + file_offset;
            if (0..8).contains(&target_rank) && (0..8).contains(&target_file) {
                attacks += Bitboard::from_index((target_rank * 8 + target_file) as usize);
            }
        }
    }

    attacks
}
// ---------------------------------------------------------------------------
// LOCAL HELPER FUNCTIONS
// ---------------------------------------------------------------------------
//Returns bits between blocker and piece, including the blocker piece
fn bits_up_to_blocker(occupancy: Bitboard, piece_position: Bitboard, ray: Bitboard) -> Bitboard {
    //Mask beyond the piece UP and DOWN
    let up_mask: Bitboard = Bitboard::create_mask(
        (piece_position.trailing_zeros() + 1) as u8,
        piece_position.leading_zeros() as u8,
    );
    let down_mask: Bitboard = piece_position.get_down_mask();

    //Occupancy below the piece on the ray
    let down_occupancy: Bitboard = occupancy & down_mask & ray;
    let up_occupancy: Bitboard = occupancy & up_mask & ray;

    //If no blockers, just return the ray without piece position
    if down_occupancy.is_empty() && up_occupancy.is_empty() {
        return ray;
    }
    //The blocker index down the board
    let down_index: u8 = match down_occupancy {
        // a value of 0 is the board edge, not the first rank
        Bitboard::EMPTY => 0,
        _ => 63 - down_occupancy.leading_zeros() as u8,
    };
    //The blocker index up the board
    let up_index: u8 = match up_occupancy {
        Bitboard::EMPTY => 63,
        _ => up_occupancy.trailing_zeros() as u8,
    };

    //Return the moves between the down blocker and up blocker on the ray
    Bitboard::create_mask(down_index, up_index - down_index + 1) & ray
}
