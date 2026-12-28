use crate::ai::evaluation::count_moves;
use crate::engine::position::Position;
use std::time::Instant;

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
