// ---------------------------------------------------------------------------
// Dependencies
// ---------------------------------------------------------------------------
use crate::engine::Position;
use crate::types::{GameState, Move, MoveList};

// ---------------------------------------------------------------------------
// Game Object
// ---------------------------------------------------------------------------
pub struct Game {
    status: GameState,
    pub position: Position,
    legal_moves: MoveList,
    //PromotionPiece#
    //#Time
}

impl Game {
    pub const EMPTY: Game = Game {
        status: GameState::None,
        position: Position::EMPTY,
        legal_moves: MoveList::EMPTY,
    };
    // ---------------------------------------------------------------------------
    // Constructors
    // ---------------------------------------------------------------------------
    //New game
    pub fn new() -> Game {
        Self::from_position(Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"))
    }

    //From FEN
    pub fn from_fen(fen: &str) -> Game {
        Self::from_position(Position::from_fen(fen))
    }
    //Fills the position and calulate legal moves and gamestate
    fn from_position(position: Position) -> Game {
        let mut game = Game {
            status: GameState::GameInProgress,
            position,
            legal_moves: MoveList::EMPTY,
        };
        game.update_movelist();
        game.update_gamestate();
        game
    }
    // ---------------------------------------------------------------------------
    // Game State Conditions
    // ---------------------------------------------------------------------------

    fn update_gamestate(&mut self) {
        let check = self.position.is_check();
        //Checkmate
        if check && self.legal_moves.len() == 0 {
            self.status = GameState::Checkmate;
            return;
        }
        //Stalemate
        if !check && self.legal_moves.len() == 0 {
            self.status = GameState::Stalemate;
            return;
        }
        //Fifty moves rule
        if self.position.is_moves_without_event() {
            self.status = GameState::FiftyMoveDraw;
            return;
        }
        //Insufficiant material
        if self.position.is_insufficiant_material() {
            self.status = GameState::InsufficiantMaterial;
            return;
        }
        //Oneside_lack_material + timeout // TODO
        //draw_by_agrement // TODO
        //Threefold Repetition // TODO

        //Game In Progress
        self.status = GameState::GameInProgress
    }

    // ---------------------------------------------------------------------------
    // Print Board
    // ---------------------------------------------------------------------------
    pub fn print_board(&self) {
        self.position.print_board();
    }
    // ---------------------------------------------------------------------------
    // Make move
    // ---------------------------------------------------------------------------
    pub fn make_move(&mut self, mv: Move) {
        if !self.legal_moves.contains(mv) {
            println!("Illegal Move");
            return;
        }
        self.position.make_move(mv);
        self.update_movelist();
        self.update_gamestate();
    }
    // ---------------------------------------------------------------------------
    // MoveList
    // ---------------------------------------------------------------------------
    pub fn update_movelist(&mut self) {
        self.position.generate_moves(&mut self.legal_moves);
    }

    pub fn get_movelist(&self) -> MoveList {
        self.legal_moves
    }

    pub fn print_movelist(&self) {
        for mv in self.legal_moves.iter() {
            mv.to_san();
        }
    }

    pub fn get_number_of_moves(&self) -> usize {
        self.legal_moves.len()
    }
}

#[cfg(test)]
mod tests {
    use super::Game;
    use crate::types::bitboard::Bitboard;
    use crate::types::GameState;

    #[test]
    fn game_refreshes_moves_and_fifty_move_state_after_a_move() {
        let mut game = Game::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 99 50");
        let mv = game
            .get_movelist()
            .iter()
            .copied()
            .find(|mv| {
                mv.from() == Bitboard::from_algebra("a1") && mv.to() == Bitboard::from_algebra("a2")
            })
            .unwrap();

        game.make_move(mv);

        assert!(matches!(&game.status, GameState::FiftyMoveDraw));
        assert!(game.get_number_of_moves() > 0);
    }
}
