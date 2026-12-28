// ---------------------------------------------------------------------------
// ### GameState type
// ---------------------------------------------------------------------------

#[derive(Debug)]
//Game Flow
pub enum GameState {
    None,
    GameInProgress,
    Checkmate,
    Stalemate,
    FiftyMoveDraw,
    InsufficiantMaterial,
    Resignation,
    DrawByAgreement,
    DrawByRepetition,
    DrawByInsu,
}