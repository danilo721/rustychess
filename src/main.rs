use chess::ai::evaluation::*;
use chess::engine::*;
//use chess::precalculation::*;
use std::time::Instant;

/*
fn export_to_txt(path: &str, content: &str) -> std::io::Result<()> {
    std::fs::write(path, content)
}
*/
fn main() -> std::io::Result<()> {
    let start = Instant::now();
    //for _ in 0..1_000_000 {
    //    let game: Game = Game::from_fen("rnbqk1nr/pppppppp/8/8/7b/5P2/PPPPP1PP/RNBQKBNR w KQkq - 0 1");
    //}

    //Test
    //let game: Game = Game::new();
    //Kiwipete
    //let game: Game = Game::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"); //Kiwipete
    //Test 3 - En Passant Discovered Check
    //let game: Game = Game::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1"); //Kiwipete
    //Test 4 - Promotion
    //let game: Game = Game::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/B1P5/8/P1P1PPPP/R2QKBNR w KQkq - 0 1"); //Kiwipete
    //Test 5 - Promotion
    //let game: Game = Game::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8"); //Kiwipete
    //Test 6 - Promotion
    let game: Game = Game::from_fen("r4rk1/1pp1qppp/p1np1n2/8/2BPP3/P1N2N2/1PP2PPP/R2Q1RK1 w - - 0 1"); //Kiwipete

    for i in 1..=4{
        let t = count_moves(&game.position, i);
        println!("Depth: {i} Moves: {t}");
    }

    //check_engine();

    let duration = start.elapsed();

    /*
    for i in 0..64 {
        let attacks = king_attack(Bitboard::from_index(i));
        println!("{:#018x},", attacks.0);
    }*/

    println!("Execution time: {:?}", duration);

    Ok(())
}

pub fn check_engine(){
    for (fen, depth) in ["rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1","r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1","8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1"].into_iter().zip([6,5,6]) {
        let game: Game = Game::from_fen(fen);
        let t = count_moves(&game.position, depth);
        println!("FEN: {fen} Depth: {depth} Moves: {t}");
    }
}
