// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::Color;
use crate::engine::bitboard::Bitboard;
use crate::engine::lut::{
    BLACK_PAWN_ATTACK, BLACK_PAWN_MOTION, KING_MOTION, KNIGHT_MOTION, WHITE_PAWN_ATTACK,
    WHITE_PAWN_MOTION,
};

// ---------------------------------------------------------------------------
// PAWN MOVES
// ---------------------------------------------------------------------------
fn pawns_move(piece_position: Bitboard, occupancy: Bitboard, color: Color) -> Bitboard {
    let rank = match color {
        Color::White => Bitboard::rank(2),
        Color::Black => Bitboard::rank(5),
    };

    let mut mv = match color {
        Color::White => Bitboard::from_u64(WHITE_PAWN_MOTION[piece_position.index()]),
        Color::Black => Bitboard::from_u64(BLACK_PAWN_MOTION[piece_position.index()]),
    };

    mv -= occupancy;

    if rank.and(&mv) {
        mv += pawns_move(mv, occupancy, color);
    }

    mv
}
pub fn pawns_attack(piece_position: Bitboard, color: Color) -> Bitboard {
    match color {
        Color::White => Bitboard::from_u64(WHITE_PAWN_ATTACK[piece_position.index()]),
        Color::Black => Bitboard::from_u64(BLACK_PAWN_ATTACK[piece_position.index()]),
    }
}
pub fn pawns(
    piece_position: Bitboard,
    occupancy: Bitboard,
    enemy_occupancy: Bitboard,
    color: Color,
    bound: Bitboard,
) -> Bitboard {
    let pawn_motion = pawns_move(piece_position, occupancy, color);
    let pawn_attack = pawns_attack(piece_position, color);

    //Return
    (pawn_motion + (pawn_attack & enemy_occupancy)) & bound
}
// ---------------------------------------------------------------------------
// ROOK
// ---------------------------------------------------------------------------
pub fn rook_attack(piece_position: Bitboard, occupancy: Bitboard) -> Bitboard {
    line_attacks(occupancy, piece_position, piece_position.get_rank())
        + line_attacks(occupancy, piece_position, piece_position.get_file())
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
pub fn knight_attack(piece_position: Bitboard) -> Bitboard {
    Bitboard::from_u64(KNIGHT_MOTION[piece_position.index()])
}
pub fn knight(piece_position: Bitboard, my_occupancy: Bitboard, bound: Bitboard) -> Bitboard {
    (knight_attack(piece_position) - my_occupancy) & bound
}
// ---------------------------------------------------------------------------
// BISHOP
// ---------------------------------------------------------------------------
pub fn bishop_attack(piece_position: Bitboard, occupancy: Bitboard) -> Bitboard {
    line_attacks(occupancy, piece_position, piece_position.get_diagonal())
        + line_attacks(
            occupancy,
            piece_position,
            piece_position.get_anti_diagonal(),
        )
}
pub fn bishop(
    piece_position: Bitboard,
    occupancy: Bitboard,
    my_occupancy: Bitboard,
    bound: Bitboard,
) -> Bitboard {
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
//All King Attacked Fields (This is also Pseudo Legal Moves)
pub fn king_attack(piece_position: Bitboard) -> Bitboard {
    Bitboard::from_u64(KING_MOTION[piece_position.index()])
}
//All King Legal Moves
pub fn king(
    my_occupancy: Bitboard,
    attacked_squares: Bitboard,
    piece_position: Bitboard,
) -> Bitboard {
    //All king pseudo moves
    let king_pseudo = king_attack(piece_position);

    //Return
    //King pseudo moves with removed checked squares and self occupancy
    king_pseudo - attacked_squares - my_occupancy
}

// ---------------------------------------------------------------------------
//LOCAL HELPER FUNCTIONS
// ---------------------------------------------------------------------------
#[inline]
fn line_attacks(occupancy: Bitboard, slider: Bitboard, line: Bitboard) -> Bitboard {
    let occupied = (occupancy.0 & line.0) | slider.0;
    let forward = occupied.wrapping_sub(slider.0 << 1);
    let reverse = occupied
        .reverse_bits()
        .wrapping_sub(slider.0.reverse_bits() << 1)
        .reverse_bits();
    Bitboard((forward ^ reverse) & line.0)
}

#[cfg(test)]
fn bits_up_to_blocker_reference(
    occupancy: Bitboard,
    piece_position: Bitboard,
    ray: Bitboard,
) -> Bitboard {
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
        Bitboard::EMPTY => ray.trailing_zeros() as u8,
        _ => 63 - down_occupancy.leading_zeros() as u8,
    };
    //The blocker index up the board
    let up_index: u8 = match up_occupancy {
        Bitboard::EMPTY => (63 - ray.leading_zeros()) as u8,
        _ => up_occupancy.trailing_zeros() as u8,
    };

    //Return the moves between the down blocker and up blocker on the ray
    let fill = up_index - down_index + 1;
    let mask = if fill == 64 {
        Bitboard::FULL
    } else {
        Bitboard::create_mask(down_index, fill)
    };
    mask & ray
}

#[cfg(test)]
mod tests {
    use super::{bishop_attack, bits_up_to_blocker_reference, rook_attack};
    use crate::engine::bitboard::Bitboard;

    #[test]
    fn hyperbola_attacks_match_the_ray_reference_for_random_occupancies() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for index in 0..64 {
            let slider = Bitboard::from_index(index);
            let expected_lines = [
                slider.get_rank() - slider,
                slider.get_file() - slider,
                slider.get_diagonal() - slider,
                slider.get_anti_diagonal() - slider,
            ];
            for _ in 0..64 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let occupancy = Bitboard(state | slider.0);
                let expected_rook =
                    bits_up_to_blocker_reference(occupancy, slider, expected_lines[0])
                        + bits_up_to_blocker_reference(occupancy, slider, expected_lines[1]);
                let expected_bishop =
                    bits_up_to_blocker_reference(occupancy, slider, expected_lines[2])
                        + bits_up_to_blocker_reference(occupancy, slider, expected_lines[3]);

                assert_eq!(rook_attack(slider, occupancy), expected_rook);
                assert_eq!(bishop_attack(slider, occupancy), expected_bishop);
            }
        }
    }
}
