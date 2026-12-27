//! Tables: a game from its lobby to its end, with the history of its moves.
//!
//! Every change goes through [`change`], which writes the table and, when the
//! rules state moved on, that version's history in one transaction.

pub mod asking;
mod history;
mod seats;
#[cfg( test )]
mod tests;
mod undo;

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::soft_delete::{ SoftDelete , check_restore , deleted_long_ago , mark_deleted , unmark_deleted };
use super::{ By , Role , messages , users };
use crate::db::{ GAMES , Tx };
use crate::encryption;
use crate::engine::{ self , Action , CLOSING_ROUNDS , MAX_PLAYERS , MIN_PLAYERS , Park , RuleError , Rules , SeatInfo , State , SystemDice };
use crate::errors::{ Refusal , Result , code , conflict , forbidden , invalid_field , not_found };
use crate::time::Time;

pub use asking::Asking;
pub use history::{ Step , state_at , steps , view_at };
pub use seats::{ SeatRequest , answer_seat , ask_seat , cancel_ask , remove_player , set_seat_bot };
pub use undo::{ Undo , go_back , redo_move , resume , undo_move };

pub const NAME_MAX_CHARS: usize = 60;
/// How long a move stays up before a computer player's next, in milliseconds.
pub const PACES: [ u32; 8 ] = [ 800 , 1500 , PACE_NORMAL , 4000 , 6000 , 10_000 , 15_000 , 25_000 ];
pub const PACE_NORMAL: u32 = 2500;

/// Who a player can be. The page draws them (static/js/characters.js).
pub const CHARACTERS: [ &str; 6 ] = [ "snail" , "toad" , "robin" , "beetle" , "hedgehog" , "newt" ];

const BOT_NAMES: [ &str; 6 ] = [ "Biscuit" , "Clover" , "Pixel" , "Juniper" , "Mochi" , "Waffles" ];

/// Where the user ids of computer players start: far above any account's, and
/// below 2^53 so a page reads them exactly.
const BOT_IDS: u64 = 1 << 52;

#[schema( name = "GameStatus" )]
pub enum Status {
	Lobby,
	Playing,
	Finished,
}

/// One player at the table.
#[schema( name = "GameSeat" )]
pub struct Seat {
	pub user_id: u64,
	pub name: String,
	/// snail, toad, robin, beetle, hedgehog or newt; no two at a table are alike.
	pub character: String,
	pub bot: bool,
	/// How well a bot plays: easy, normal or hard. Empty for a person.
	pub level: String,
	/// The person this seat belongs to while a bot plays it for them, or null.
	pub human: Option<u64>,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
pub struct Game {
	pub id: String,
	pub name: String,
	pub host_id: u64,
	pub max_players: usize,
	pub status: Status,
	pub seats: Vec<Seat>,
	pub closing: u32,
	#[serde( default )]
	pub park: Park,
	#[serde( default )]
	pub rules: Rules,
	pub pace_ms: u32,
	pub state: Option<State>,
	pub undo: Undo,
	/// Everyone seated may undo, not only the host.
	pub undo_all: bool,
	/// People are asked before a stall is bought.
	#[serde( default )]
	pub ask_buy: bool,
	/// For trying things out: its yes or no answers are not kept.
	#[serde( default )]
	pub practice: bool,
	/// Nobody moves, the computer neither, until somebody resumes.
	#[serde( default )]
	pub paused: bool,
	/// How far the yes or no questions of this version have come.
	#[serde( default )]
	pub asking: Asking,
	/// People who want a computer player's seat, oldest first.
	#[serde( default )]
	pub requests: Vec<SeatRequest>,
	/// The table made from this one by "play again".
	pub next_id: Option<String>,
	/// Goes up with every change, so a page can ask whether it is behind.
	pub rev: u64,
	pub created_at: Time,
	pub updated_at: Time,
	pub deleted_at: Option<Time>,
	pub deleted_by: u64,
}

impl SoftDelete for Game {
	fn deleted_at( &self ) -> Option<Time> {
		self.deleted_at
	}

	fn deleted_by( &self ) -> u64 {
		self.deleted_by
	}

	fn set_deleted( &mut self , at: Option<Time> , by: u64 ) {
		( self.deleted_at , self.deleted_by ) = ( at , by );
	}
}

impl Game {
	pub fn seat_of( &self , user_id: u64 ) -> Option<usize> {
		self.seats.iter().position( |seat| seat.user_id == user_id )
	}

	/// Whether the computer has a move to make now.
	pub fn bot_due( &self ) -> bool {
		!self.undo.held && !self.paused && self.bot_has_move()
	}

	pub fn bot_has_move( &self ) -> bool {
		self.state.as_ref().is_some_and( |state| engine::bot_next( state ).is_some() )
	}

	/// The rules state's version, 0 in a lobby.
	pub fn version( &self ) -> u64 {
		self.state.as_ref().map_or( 0 , |state| state.version )
	}

	fn must_be( &self , status: Status ) -> Result<()> {
		if self.status == status {
			return Ok( () );
		}
		Err( conflict( match status {
			Status::Lobby => "this game has already started",
			_ => "this game is not being played",
		} )
		.into() )
	}

	fn must_run( &self ) -> Result<()> {
		if self.paused {
			return Err( conflict( "the game is paused" ).into() );
		}
		Ok( () )
	}

	fn state_mut( &mut self ) -> Result<&mut State> {
		self.must_be( Status::Playing )?;
		self.state.as_mut().ok_or_else( || conflict( "this game is not being played" ).into() )
	}

	fn seated( &self , user_id: u64 ) -> Result<usize> {
		self.seat_of( user_id ).ok_or_else( || conflict( "you are not seated in this game" ).into() )
	}

	/// The character asked for, or the first free one.
	fn free_character( &self , wanted: Option<&str> ) -> Result<String> {
		let is_free = |name: &str| self.seats.iter().all( |seat| seat.character != name );
		match wanted {
			None => Ok( CHARACTERS.into_iter().find( |name| is_free( name ) ).unwrap_or_default().to_string() ),
			Some( name ) if !CHARACTERS.contains( &name ) => {
				Err( invalid_field( "character" , "there is no such character" ).into() )
			}
			Some( name ) if !is_free( name ) => Err( conflict( "someone else has that character" ).into() ),
			Some( name ) => Ok( name.to_string() ),
		}
	}

	fn free_bot_id( &self ) -> u64 {
		( BOT_IDS + 1.. ).find( |id| self.seat_of( *id ).is_none() ).expect( "a free bot id" )
	}

	fn seat_bot( &mut self , level: &str ) -> Result<()> {
		let name = BOT_NAMES.into_iter().find( |name| self.seats.iter().all( |seat| seat.name != *name ) );
		self.seats.push( Seat {
			user_id: self.free_bot_id(),
			name: name.unwrap_or( "Bot" ).to_string(),
			character: self.free_character( None )?,
			bot: true,
			level: level.to_string(),
			human: None,
		} );
		Ok( () )
	}

	fn seat_infos( &self ) -> Vec<SeatInfo> {
		self.seats
			.iter()
			.map( |seat| SeatInfo {
				user_id: seat.user_id,
				name: seat.name.clone(),
				character: seat.character.clone(),
				bot: seat.bot,
				level: seat.level.clone(),
			} )
			.collect()
	}

	fn after_move( &mut self , before: u64 ) {
		if self.state.as_ref().is_some_and( |state| state.phase == engine::Phase::Finished ) {
			self.status = Status::Finished;
		}
		let after = self.version();
		self.undo.moved( before , after );
	}
}

fn rule( err: RuleError ) -> Refusal {
	conflict( err.0 )
}

pub fn get( tx: &Tx , id: &str ) -> Result<Game> {
	tx.get::<Game>( GAMES , id )?
		.filter( |game| !game.is_deleted() )
		.ok_or_else( || not_found( "there is no such game" ).into() )
}

/// Every table, newest first.
pub fn list( tx: &Tx ) -> Result<Vec<Game>> {
	let mut games = tx.list::<Game>( GAMES )?;
	games.retain( |game| !game.is_deleted() );
	games.sort_by( |a , b| b.created_at.cmp( &a.created_at ).then_with( || a.id.cmp( &b.id ) ) );
	Ok( games )
}

/// Changes one table, or leaves it as it was when `work` fails.
fn change( tx: &Tx , id: &str , work: impl FnOnce( &mut Game ) -> Result<()> ) -> Result<Game> {
	let mut game = get( tx , id )?;
	let before = game.version();
	let seen = game.state.as_ref().map_or( 0 , |state| state.log_seq );
	work( &mut game )?;
	game.rev += 1;
	game.updated_at = Time::now();
	if let Some( state ) = game.state.as_ref().filter( |state| state.version != before ) {
		history::record( tx , &game.id , state , seen )?;
	}
	tx.put( GAMES , &game.id , &game )?;
	Ok( game )
}

/// [`change`] for what only the host, or an admin, may do.
fn host_change( tx: &Tx , id: &str , by: &By , work: impl FnOnce( &mut Game ) -> Result<()> ) -> Result<Game> {
	let is_admin = is_admin( tx , by )?;
	change( tx , id , |game| {
		if game.host_id != by.id() && !is_admin {
			return Err( forbidden( code::FORBIDDEN , "only the host can do that" ).into() );
		}
		work( game )
	} )
}

fn is_admin( tx: &Tx , by: &By ) -> Result<bool> {
	Ok( match by {
		By::Operator => true,
		By::Account { id , .. } => users::get( tx , *id )?.is_some_and( |user| user.role >= Role::Admin ),
	} )
}

fn clean_name( text: &str ) -> Result<String> {
	let name = text.trim();
	if name.is_empty() || name.chars().count() > NAME_MAX_CHARS {
		return Err( invalid_field( "name" , format!( "name must be 1 to {NAME_MAX_CHARS} characters" ) ).into() );
	}
	Ok( name.to_string() )
}

fn check_closing( rounds: u32 ) -> Result<()> {
	if CLOSING_ROUNDS.contains( &rounds ) {
		return Ok( () );
	}
	Err( invalid_field( "closing" , "closing must be 0, 25, 50 or 100" ).into() )
}

fn check_pace( pace_ms: u32 ) -> Result<()> {
	if PACES.contains( &pace_ms ) {
		return Ok( () );
	}
	Err( invalid_field( "pace_ms" , "pace_ms must be 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000" ).into() )
}

pub struct NewGame<'a> {
	pub name: &'a str,
	pub max_players: usize,
	pub closing: u32,
	pub park: Park,
	pub rules: Rules,
	pub pace_ms: u32,
	pub ask_buy: bool,
	pub practice: bool,
	pub character: Option<&'a str>,
}

/// Opens a lobby with its host in the first seat.
pub fn create( tx: &Tx , user_id: u64 , new: NewGame ) -> Result<Game> {
	let name = clean_name( new.name )?;
	if !( MIN_PLAYERS..=MAX_PLAYERS ).contains( &new.max_players ) {
		return Err( invalid_field( "max_players" , "max_players must be 2, 3 or 4" ).into() );
	}
	check_closing( new.closing )?;
	check_pace( new.pace_ms )?;
	let now = Time::now();
	let mut game = Game {
		id: encryption::random_token::<9>(),
		name,
		host_id: user_id,
		max_players: new.max_players,
		status: Status::Lobby,
		seats: Vec::new(),
		closing: new.closing,
		park: new.park,
		rules: new.rules,
		pace_ms: new.pace_ms,
		state: None,
		undo: Undo::default(),
		undo_all: false,
		ask_buy: new.ask_buy,
		practice: new.practice,
		paused: false,
		asking: Asking::default(),
		requests: Vec::new(),
		next_id: None,
		rev: 1,
		created_at: now,
		updated_at: now,
		deleted_at: None,
		deleted_by: 0,
	};
	sit( tx , &mut game , user_id , new.character )?;
	tx.put( GAMES , &game.id , &game )?;
	Ok( game )
}

fn sit( tx: &Tx , game: &mut Game , user_id: u64 , character: Option<&str> ) -> Result<()> {
	let character = game.free_character( character )?;
	let name = users::require( tx , user_id )?.display_name;
	game.seats.push( Seat { user_id , name , character , bot: false , level: String::new() , human: None } );
	Ok( () )
}

pub fn join( tx: &Tx , id: &str , user_id: u64 , character: Option<&str> ) -> Result<Game> {
	change( tx , id , |game| {
		if game.seat_of( user_id ).is_some() {
			return Err( conflict( "you are already seated in this game" ).into() );
		}
		game.must_be( Status::Lobby )?;
		if game.seats.len() >= game.max_players {
			return Err( conflict( "every seat in this game is taken" ).into() );
		}
		sit( tx , game , user_id , character )
	} )
}

/// Gives up a lobby seat. The next person becomes host when the host leaves;
/// `None` when nobody is left, and the table is gone.
pub fn leave( tx: &Tx , id: &str , user_id: u64 ) -> Result<Option<Game>> {
	let game = change( tx , id , |game| {
		let seat = game.seated( user_id )?;
		game.must_be( Status::Lobby )?;
		game.seats.remove( seat );
		if game.host_id == user_id {
			game.host_id = game.seats.iter().find( |seat| !seat.bot ).map_or( 0 , |seat| seat.user_id );
		}
		Ok( () )
	} )?;
	if game.host_id != 0 {
		return Ok( Some( game ) );
	}
	remove( tx , id )?;
	Ok( None )
}

/// Picks another character, in the lobby.
pub fn set_character( tx: &Tx , id: &str , user_id: u64 , character: &str ) -> Result<Game> {
	change( tx , id , |game| {
		let seat = game.seated( user_id )?;
		game.must_be( Status::Lobby )?;
		if game.seats[ seat ].character != character {
			game.seats[ seat ].character = game.free_character( Some( character ) )?;
		}
		Ok( () )
	} )
}

pub fn add_bot( tx: &Tx , id: &str , by: &By , level: &str ) -> Result<Game> {
	if !engine::valid_level( level ) {
		return Err( invalid_field( "level" , "level must be easy, normal or hard" ).into() );
	}
	host_change( tx , id , by , |game| {
		game.must_be( Status::Lobby )?;
		if game.seats.len() >= game.max_players {
			return Err( conflict( "every seat in this game is taken" ).into() );
		}
		game.seat_bot( level )
	} )
}

pub fn remove_bot( tx: &Tx , id: &str , by: &By , bot_id: u64 ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		game.must_be( Status::Lobby )?;
		let seat = game.seat_of( bot_id ).filter( |seat| game.seats[ *seat ].bot );
		game.seats.remove( seat.ok_or_else( || not_found( "there is no such bot at this table" ) )? );
		Ok( () )
	} )
}

pub fn start( tx: &Tx , id: &str , by: &By ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		game.must_be( Status::Lobby )?;
		if game.seats.len() < MIN_PLAYERS {
			return Err( conflict( "a game needs at least 2 players" ).into() );
		}
		let mut state = State::new( &mut SystemDice , &game.seat_infos() , game.closing , game.park , game.rules );
		state.ask_buy = game.ask_buy;
		game.state = Some( state );
		game.status = Status::Playing;
		game.after_move( 0 );
		Ok( () )
	} )
}

/// Makes a move. `version` is the one the player was looking at, so a second
/// press, or a press that comes late, does nothing.
pub fn play( tx: &Tx , id: &str , user_id: u64 , version: u64 , action: Action ) -> Result<Game> {
	change( tx , id , |game| {
		let seat = game.seated( user_id )?;
		game.must_run()?;
		let state = game.state_mut()?;
		let before = state.version;
		if version != before {
			return Err( conflict( "the game has moved on: look at it again" ).with( "version" , before ).into() );
		}
		engine::apply( state , &mut SystemDice , seat , action ).map_err( rule )?;
		game.after_move( before );
		Ok( () )
	} )
}

/// Makes the computer's next move. `None` when it has none.
pub fn bot_step( tx: &Tx , id: &str ) -> Result<Option<Game>> {
	if !get( tx , id )?.bot_due() {
		return Ok( None );
	}
	change( tx , id , |game| {
		let state = game.state_mut()?;
		let before = state.version;
		if let Some( ( seat , action ) ) = engine::bot_next( state ) {
			engine::apply( state , &mut SystemDice , seat , action ).map_err( rule )?;
		}
		game.after_move( before );
		Ok( () )
	} )
	.map( Some )
}

/// Starts a game over at the same table, with the same players and settings.
/// Works on a finished game too. Undo brings the old game back.
pub fn restart( tx: &Tx , id: &str , by: &By , by_name: &str ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		let seats = game.seat_infos();
		let state = game.state.as_mut().ok_or_else( || conflict( "this game has not started yet" ) )?;
		let before = state.version;
		state.restart( &mut SystemDice , &seats , by_name );
		game.status = Status::Playing;
		game.paused = false;
		game.next_id = None;
		game.after_move( before );
		Ok( () )
	} )
}

/// Stops a game with no winner. It stays, to be looked at.
pub fn end( tx: &Tx , id: &str , by: &By ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		game.state_mut()?.end();
		game.status = Status::Finished;
		// A game ended by hand stays ended.
		game.undo = Undo::default();
		Ok( () )
	} )
}

pub fn rename( tx: &Tx , id: &str , by: &By , name: &str ) -> Result<Game> {
	let name = clean_name( name )?;
	host_change( tx , id , by , |game| {
		game.name = name;
		Ok( () )
	} )
}

/// Stops the table for everyone until somebody resumes. Anyone seated may.
pub fn pause( tx: &Tx , id: &str , user_id: u64 ) -> Result<Game> {
	change( tx , id , |game| {
		if game.host_id != user_id {
			game.seated( user_id )?;
		}
		game.state_mut()?;
		game.paused = true;
		Ok( () )
	} )
}

/// The settings a host may change at any time; `None` leaves one as it is.
#[derive( Default )]
pub struct Options {
	pub pace_ms: Option<u32>,
	pub closing: Option<u32>,
	pub undo_all: Option<bool>,
	pub ask_buy: Option<bool>,
	pub practice: Option<bool>,
}

pub fn set_options( tx: &Tx , id: &str , by: &By , options: Options ) -> Result<Game> {
	options.pace_ms.map_or( Ok( () ) , check_pace )?;
	options.closing.map_or( Ok( () ) , check_closing )?;
	host_change( tx , id , by , |game| {
		game.pace_ms = options.pace_ms.unwrap_or( game.pace_ms );
		game.undo_all = options.undo_all.unwrap_or( game.undo_all );
		game.practice = options.practice.unwrap_or( game.practice );
		if let Some( ask_buy ) = options.ask_buy {
			game.ask_buy = ask_buy;
			if let Some( state ) = &mut game.state {
				state.ask_buy = ask_buy;
			}
		}
		if let Some( closing ) = options.closing {
			game.closing = closing;
			if let Some( state ) = &mut game.state {
				state.closing = closing;
			}
		}
		Ok( () )
	} )
}

/// Has the computer play one's own seat, or stop.
pub fn set_auto( tx: &Tx , id: &str , user_id: u64 , on: bool ) -> Result<Game> {
	change( tx , id , |game| {
		let seat = game.seated( user_id )?;
		game.state_mut()?.set_auto( seat , on );
		Ok( () )
	} )
}

/// Opens a new table like a finished one, with its bots; the others are shown
/// the way there. A second press goes to the same table.
pub fn play_again( tx: &Tx , id: &str , user_id: u64 ) -> Result<Game> {
	let old = get( tx , id )?;
	let seat = old.seated( user_id )?;
	old.must_be( Status::Finished ).map_err( |_| conflict( "this game is not over yet" ) )?;
	if let Some( next ) = &old.next_id
		&& let Ok( game ) = get( tx , next )
	{
		let is_open = game.status == Status::Lobby && game.seats.len() < game.max_players;
		return if game.seat_of( user_id ).is_none() && is_open { join( tx , next , user_id , None ) } else { Ok( game ) };
	}
	let made = create(
		tx,
		user_id,
		NewGame {
			name: &old.name,
			max_players: old.max_players,
			closing: old.closing,
			park: old.park,
			rules: old.rules,
			pace_ms: old.pace_ms,
			ask_buy: old.ask_buy,
			practice: old.practice,
			character: Some( &old.seats[ seat ].character ),
		},
	)?;
	let game = change( tx , &made.id , |game| {
		old.seats.iter().filter( |seat| seat.bot && seat.human.is_none() ).try_for_each( |bot| game.seat_bot( &bot.level ) )
	} )?;
	change( tx , id , |old| {
		old.next_id = Some( game.id.clone() );
		Ok( () )
	} )?;
	Ok( game )
}

/// Deletes a table. It can be put back for ten minutes.
pub fn delete( tx: &Tx , id: &str , by: &By ) -> Result<()> {
	host_change( tx , id , by , |game| {
		mark_deleted( game , by.id() );
		Ok( () )
	} )?;
	Ok( () )
}

pub fn restore( tx: &Tx , id: &str , by: &By ) -> Result<Game> {
	let mut game = tx.get::<Game>( GAMES , id )?.ok_or_else( || not_found( "there is no such game" ) )?;
	check_restore( tx , &game , by )?;
	unmark_deleted( &mut game );
	game.rev += 1;
	tx.put( GAMES , id , &game )?;
	Ok( game )
}

fn remove( tx: &Tx , id: &str ) -> Result<()> {
	history::forget( tx , id )?;
	messages::forget( tx , id )?;
	tx.delete( GAMES , id )?;
	Ok( () )
}

/// Removes the tables deleted too long ago to put back.
pub fn purge( tx: &Tx ) -> Result<usize> {
	let doomed: Vec<Game> = tx.list::<Game>( GAMES )?.into_iter().filter( deleted_long_ago ).collect();
	for game in &doomed {
		remove( tx , &game.id )?;
	}
	Ok( doomed.len() )
}
