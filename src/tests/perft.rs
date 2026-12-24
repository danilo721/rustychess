use crate::ai::evaluation::count_moves;
use crate::engine::position::Position;
use crate::types::{Bitboard, CastleFlags, Color, MoveList, Piece};
use std::time::Instant;


fn legal_moves(position: &Position) -> MoveList {
    let mut moves = MoveList::EMPTY;
    position.generate_moves(&mut moves);
    moves
}

const PERFT_POSITIONS: [(&str, u8, u64); 8] = [
    (
        "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
        5,
        10_819,
    ),
    (
        "4k3/8/8/8/8/8/2N5/4K3 w - - 0 1",
        5,
        44_428,
    ),
    (
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        6,
        119_060_324,
    ),
    (
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        5,
        193_690_690,
    ),
    ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 6, 11_030_083),
    (
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        5,
        15_833_292,
    ),
    (
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 0 1",
        5,
        89_941_194,
    ),
    (
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        4,
        3_894_594,
    ),
];

#[test]
fn checks_all_perft_positions_at_their_specified_depth() {
    let start = Instant::now();
    for (fen, depth, expected) in PERFT_POSITIONS {
        let position = Position::from_fen(fen);

        assert_eq!(
            count_moves(&position, depth),
            expected,
            "{fen} at depth {depth}"
        );
    }
    let duration = start.elapsed();
    println!("Execution time: {:?}", duration);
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
