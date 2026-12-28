use crate::engine::position::Position;
use crate::types::MoveList;

pub fn count_moves(position: &Position, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }

    let mut moves = MoveList::EMPTY;
    position.generate_moves(&mut moves);
    if depth == 1 {
        return moves.len() as u64;
    }

    moves
        .iter()
        .copied()
        .map(|mv| {
            let mut next = position.clone();
            next.make_move(mv);
            count_moves(&next, depth - 1)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::count_moves;
    use crate::engine::position::Position;

    #[test]
    fn counts_starting_position_move_sequences_by_depth() {
        let position = Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");

        assert_eq!(count_moves(&position, 0), 1);
        assert_eq!(count_moves(&position, 1), 20);
        assert_eq!(count_moves(&position, 2), 400);
        assert_eq!(count_moves(&position, 3), 8_902);
        assert_eq!(count_moves(&position, 4), 197_281);
        assert_eq!(count_moves(&position, 5), 4_865_609);
    }

    #[test]
    fn counts_kiwipete_perft() {
        let position = Position::from_fen(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        );

        assert_eq!(count_moves(&position, 1), 48);
        assert_eq!(count_moves(&position, 2), 2_039);
        assert_eq!(count_moves(&position, 3), 97_862);
        assert_eq!(count_moves(&position, 4), 4_085_603);
    }

    #[test]
    fn counts_position_three_perft() {
        let position = Position::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1");

        assert_eq!(count_moves(&position, 1), 14);
        assert_eq!(count_moves(&position, 2), 191);
        assert_eq!(count_moves(&position, 3), 2_812);
        assert_eq!(count_moves(&position, 4), 43_238);
    }
}
