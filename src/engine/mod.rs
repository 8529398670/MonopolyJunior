//! The rules of the game, with no I/O: a state, the moves on it, what one
//! seat may see of it, and the computer players.

pub mod arena;
pub mod board;
mod bot;
pub mod dice;
mod moves;
mod state;
#[cfg( test )]
mod tests;
mod view;

pub use board::{ Park , Rules };
pub use bot::{ LEVELS , bot_next , ranked , valid_level };
pub use dice::SystemDice;
pub use moves::{ Action , RuleError , apply };
pub use state::{ CLOSING_ROUNDS , DEFAULT_CLOSING , LogEntry , Phase , SeatInfo , State };
pub use view::{ StallView , View , view_for };

pub const MIN_PLAYERS: usize = 2;
pub const MAX_PLAYERS: usize = 4;
