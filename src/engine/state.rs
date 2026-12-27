//! A whole game, as it is stored.

use macros::schema;
use serde::{ Deserialize , Serialize };
use serde_json::Value;

use super::board::{ Kind , Park , Rules , START_MONEY , signs_for };
use super::dice::{ Dice , shuffle };

/// How many log entries the state itself carries.
const LOG_KEEP: usize = 80;

/// What the game waits for.
#[schema]
pub enum Phase {
	/// The player on turn rolls.
	Roll,
	/// The player on turn picks where a free stall goes.
	Choose,
	/// The player on turn says whether to buy the stall they stand on.
	Buy,
	Finished,
}

/// The closing times a table may have, in rounds; 0 never closes.
pub const CLOSING_ROUNDS: [ u32; 4 ] = [ 0 , 25 , 50 , 100 ];
pub const DEFAULT_CLOSING: u32 = 100;

/// A player at the start of a game.
#[derive( Debug , Clone )]
pub struct SeatInfo {
	pub user_id: u64,
	pub name: String,
	pub character: String,
	pub bot: bool,
	pub level: String,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
pub struct Player {
	pub user_id: u64,
	pub name: String,
	pub character: String,
	pub bot: bool,
	/// A person's seat the computer plays until they turn it off.
	pub auto: bool,
	pub level: String,
	pub at: usize,
	pub cash: u32,
	/// Signs not yet on the board.
	pub signs: u32,
}

/// One line of what happened. The lines of the newest version, in order, are
/// also what the page animates.
#[schema]
pub struct LogEntry {
	pub n: u64,
	/// The seat that did it, or null for the table.
	pub seat: Option<usize>,
	/// started, rolled, moved, pocket_money, bought, passed_up, too_dear, short, paid_rent, own_stall, no_signs, show, puddle,
	/// well, card, free_stall, card_void, again, broke, closing, finished, ended, undo, redo, back, late,
	/// restarted, seat_bot, seat_person, seat_taken, auto_on or auto_off.
	pub kind: String,
	/// The details, by kind: amounts, spaces by their place in the park and seats.
	pub args: Value,
	/// The version of the game this line's move made.
	pub v: u64,
	/// The line in words, with the names of the spaces. Only MCP tools send it.
	#[field( omit )]
	pub text: Option<String>,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
pub struct State {
	#[serde( default )]
	pub park: Park,
	#[serde( default )]
	pub rules: Rules,
	/// People are asked before a stall is bought. The printed rules buy it at once.
	#[serde( default )]
	pub ask_buy: bool,
	pub players: Vec<Player>,
	/// Who owns each space, by seat.
	pub owners: Vec<Option<usize>>,
	/// Money in the wishing well; always 0 in the standard rules.
	pub well: u32,
	/// What the bank has given out, less what it took in: the money in play.
	pub issued: i64,
	/// Cards by their place in the park's deck, drawn from the end.
	pub deck: Vec<usize>,
	pub used: Vec<usize>,
	pub phase: Phase,
	pub turn: usize,
	/// The seat that went first, and how many rounds have begun.
	pub first: usize,
	pub round: u32,
	/// The park closes after this many rounds and the richest player wins: a
	/// game between equals could go on for ever. 0 never closes.
	pub closing: u32,
	/// Where the free stall may go, in `Phase::Choose`.
	pub choices: Vec<usize>,
	/// More than one when they tie.
	pub winners: Vec<usize>,
	/// Feeds the computer players' chance decisions. It never leaves the server.
	pub seed: u64,
	pub version: u64,
	pub log_seq: u64,
	pub log: Vec<LogEntry>,
}

impl State {
	/// A new game. Who goes first is drawn by lot.
	pub fn new( dice: &mut dyn Dice , seats: &[ SeatInfo ] , closing: u32 , park: Park , rules: Rules ) -> State {
		let signs = signs_for( seats.len() );
		let mut deck: Vec<usize> = ( 0..park.cards().len() ).collect();
		shuffle( dice , &mut deck );
		let first = dice.below( seats.len() );
		let players: Vec<Player> = seats
			.iter()
			.map( |seat| Player {
				user_id: seat.user_id,
				name: seat.name.clone(),
				character: seat.character.clone(),
				bot: seat.bot,
				auto: false,
				level: seat.level.clone(),
				at: 0,
				cash: START_MONEY,
				signs,
			} )
			.collect();
		let mut state = State {
			park,
			rules,
			ask_buy: false,
			issued: i64::from( START_MONEY ) * players.len() as i64,
			turn: first,
			first,
			round: 1,
			closing,
			players,
			owners: vec![ None; park.spaces().len() ],
			well: 0,
			deck,
			used: Vec::new(),
			phase: Phase::Roll,
			choices: Vec::new(),
			winners: Vec::new(),
			seed: dice.next_u64(),
			version: 0,
			log_seq: 0,
			log: Vec::new(),
		};
		state.note( Some( state.turn ) , "started" , Value::Null );
		state.version = 1;
		state
	}

	/// Whether the park still is what the game was dealt for: its layout may
	/// have changed since.
	pub fn fits( &self ) -> bool {
		let spaces = self.park.spaces();
		let cards = self.park.cards().len();
		self.owners.len() == spaces.len()
			&& self.deck.len() + self.used.len() == cards
			&& self.players.iter().all( |player| player.at < spaces.len() )
			&& self.owners.iter().zip( spaces ).all( |( owner , space )| owner.is_none() || matches!( space.kind , Kind::Stall { .. } ) )
	}

	pub fn seat_of( &self , user_id: u64 ) -> Option<usize> {
		self.players.iter().position( |player| player.user_id == user_id )
	}

	/// Whether the computer plays this seat now.
	pub fn is_computer( &self , seat: usize ) -> bool {
		self.players[ seat ].bot || self.players[ seat ].auto
	}

	/// Adds a line for the version being made.
	pub fn note( &mut self , seat: Option<usize> , kind: &str , args: Value ) {
		self.log_seq += 1;
		self.log.push( LogEntry {
			n: self.log_seq,
			seat,
			kind: kind.to_string(),
			args,
			v: self.version + 1,
			text: None,
		} );
		if self.log.len() > LOG_KEEP {
			self.log.drain( ..self.log.len() - LOG_KEEP );
		}
	}

	/// Stops the game with no winner.
	pub fn end( &mut self ) {
		if self.phase == Phase::Finished {
			return;
		}
		self.phase = Phase::Finished;
		self.choices.clear();
		self.note( None , "ended" , Value::Null );
		self.version += 1;
	}

	/// Puts the board back as `earlier` had it. The version and the log go on
	/// from here, so the history has it as one more step, and who plays each
	/// seat stays as it is now.
	pub fn rewind( &mut self , earlier: State , kind: &str , by: &str ) {
		let now = std::mem::replace( self , earlier );
		( self.version , self.log_seq , self.log ) = ( now.version , now.log_seq , now.log );
		for ( player , is ) in self.players.iter_mut().zip( now.players ) {
			player.user_id = is.user_id;
			player.name = is.name;
			player.character = is.character;
			player.bot = is.bot;
			player.auto = is.auto;
			player.level = is.level;
		}
		self.note( None , kind , serde_json::json!( { "by": by } ) );
		self.version += 1;
	}

	/// Starts over with the same players. The version and the log go on from
	/// here, so the old game stays in the history and can be undone to.
	pub fn restart( &mut self , dice: &mut dyn Dice , seats: &[ SeatInfo ] , by: &str ) {
		let mut new = State::new( dice , seats , self.closing , self.park , self.rules );
		new.ask_buy = self.ask_buy;
		let now = std::mem::replace( self , new );
		( self.version , self.log_seq , self.log ) = ( now.version , now.log_seq , now.log );
		for ( player , was ) in self.players.iter_mut().zip( now.players ) {
			player.auto = was.auto;
		}
		self.note( None , "restarted" , serde_json::json!( { "by": by } ) );
		self.note( Some( self.turn ) , "started" , Value::Null );
		self.version += 1;
	}

	/// Gives a computer player's seat to a person who was not in the game.
	pub fn take_seat( &mut self , seat: usize , user_id: u64 , name: &str ) {
		let player = &mut self.players[ seat ];
		let was = std::mem::replace( &mut player.name , name.to_string() );
		( player.bot , player.auto , player.user_id ) = ( false , false , user_id );
		player.level.clear();
		self.note( Some( seat ) , "seat_taken" , serde_json::json!( { "was": was } ) );
		self.version += 1;
	}

	/// Hands a seat to a computer player, or back to a person.
	pub fn set_seat_bot( &mut self , seat: usize , bot: bool , user_id: u64 , by: &str ) {
		let player = &mut self.players[ seat ];
		( player.bot , player.auto , player.user_id ) = ( bot , false , user_id );
		let kind = if bot { "seat_bot" } else { "seat_person" };
		self.note( Some( seat ) , kind , serde_json::json!( { "by": by } ) );
		self.version += 1;
	}

	/// Has the computer play a person's seat for them, or stop.
	pub fn set_auto( &mut self , seat: usize , on: bool ) {
		if self.players[ seat ].auto == on {
			return;
		}
		self.players[ seat ].auto = on;
		self.note( Some( seat ) , if on { "auto_on" } else { "auto_off" } , Value::Null );
		self.version += 1;
	}
}
