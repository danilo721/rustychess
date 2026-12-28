pub mod bitboard;
pub mod moves;
pub mod castle;
pub mod piece;
pub mod gamestate;
pub mod lut;
pub mod errors;


pub use bitboard::Bitboard; 
pub use piece::{Color, Piece};
pub use castle::{CastleFlags, Castling};
pub use moves::{Move, MoveList};
pub use gamestate::GameState; //TODO
pub use errors::Errors; //TODO