use chess::engine::{Game};
use chess::ai::evaluation::count_moves;

struct EngineChecker {}

impl EngineChecker{
    pub const TEST_NAMES: [&'static str; 6] = ["Initial Position", "Kiwipete", "En Passant Discovered Check", "Promotion","Pins and discovered checks", "Complex endgame with promotion"];
    pub const FENS: [(&'static str, u8); 6] = [
        ("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 6),
        ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 5),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 6),
        ("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 5),
        ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 0 1", 5),
        ("r4rk1/1pp1qppp/p1np1n2/8/2BPP3/P1N2N2/1PP2PPP/R2Q1RK1 w - - 0 1", 4)
    ];
    pub const MOVES: [u64; 6] = [119060324, 193690690, 11030083, 15833292, 89941194, 3894594];
}


fn main() -> std::io::Result<()> {
    for (i, (fen, depth)) in EngineChecker::FENS.iter().enumerate() {
        let game: Game = Game::from_fen(fen);
        let t = count_moves(&game.position, *depth);
        println!("Test: {} Depth: {} Moves: {} Actual: {}", EngineChecker::TEST_NAMES[i], *depth, t, EngineChecker::MOVES[i]);
    }
    
    Ok(())
}