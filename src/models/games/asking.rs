//! The yes or no questions of a table: which one is open, what an answer
//! does, and an answer that comes after the game has moved on.
//!
//! A move is named `roll`, `buy` or `place_<space>`; `pass` is the default
//! when buying would take the player's last money, and so end the game.

use serde::{ Deserialize , Serialize };

use super::{ Game , Status , change , history , rule };
use crate::db::Tx;
use crate::engine::{ self , Action , Phase , State , SystemDice };
use crate::errors::{ Result , conflict , invalid_field };
use crate::models::voice::style::RollNo;
use crate::models::voice::{ self , Answer , Answerer , Entry , How , Mode };
use crate::time::Time;

/// Where a no to rolling may pause the game, the first one asks again and this
/// many pause it.
const ROLL_REFUSALS: usize = 2;

#[derive( Debug , Clone , Default , Serialize , Deserialize )]
pub struct Asking {
	/// The version `refused` is about.
	version: u64,
	refused: Vec<String>,
	/// The latest move the game made after silence.
	last: Option<Defaulted>,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
struct Defaulted {
	user_id: u64,
	/// The version that was asked about, and the one the move made.
	version: u64,
	made: u64,
	/// The question left without an answer, and the move the game made.
	question: String,
	did: String,
}

/// The choices open now, the best one first, and what silence does.
#[derive( Debug , Clone , PartialEq , Eq )]
pub struct Open {
	pub moves: Vec<String>,
	pub default: String,
	/// Whether the player has just said no to rolling.
	pub again: bool,
}

/// What an answer did.
pub struct Answered {
	pub game: Game,
	/// The move the game chose itself, for it to say so.
	pub by_game: Option<String>,
}

/// An answer on its way in.
pub struct Reply<'a> {
	pub version: u64,
	/// The question it answers.
	pub question: &'a str,
	pub answer: Answer,
	pub by: Answerer,
	pub ms: Option<u32>,
	pub wording: usize,
	/// The words an agent heard.
	pub heard: &'a str,
	/// The question before it had "say yes" in it.
	pub prompted: bool,
	pub how: Option<How>,
	/// Whether silence may move although there is no time limit: the helpers
	/// chose that the game plays on after a long one.
	pub may_default: bool,
}

/// `place_12` is the kind `place` at space 12.
pub fn parts( name: &str ) -> ( &str , Option<usize> ) {
	match name.split_once( '_' ) {
		Some( ( kind , at ) ) => ( kind , at.parse().ok() ),
		None => ( name , None ),
	}
}

fn action_of( name: &str ) -> Result<Action> {
	Ok( match parts( name ) {
		( "roll" , None ) => Action::Roll,
		( "buy" , None ) => Action::Buy( true ),
		( "pass" , None ) => Action::Buy( false ),
		( "place" , Some( at ) ) => Action::Place( at ),
		_ => return Err( invalid_field( "move" , "there is no such move" ).into() ),
	} )
}

impl Game {
	/// The questions for this person now, or `None` when nothing waits on them.
	pub fn open_questions( &self , user_id: u64 , ask_roll: bool ) -> Option<Open> {
		let state = self.state.as_ref().filter( |state| self.status == Status::Playing && state.fits() )?;
		let seat = self.seat_of( user_id )?;
		if self.paused || state.turn != seat || state.is_computer( seat ) {
			return None;
		}
		let refused: &[ String ] = if self.asking.version == state.version { &self.asking.refused } else { &[] };
		Some( match state.phase {
			Phase::Finished => return None,
			Phase::Roll => Open {
				moves: if ask_roll { vec![ "roll".into() ] } else { Vec::new() },
				default: "roll".into(),
				again: !refused.is_empty(),
			},
			Phase::Buy => {
				let player = &state.players[ seat ];
				let is_last = state.park.price( player.at ) >= player.cash;
				Open { moves: vec![ "buy".into() ] , default: if is_last { "pass" } else { "buy" }.into() , again: false }
			}
			Phase::Choose => {
				let ranked: Vec<String> = engine::ranked( state ).into_iter().map( |at| format!( "place_{at}" ) ).collect();
				let moves: Vec<String> = ranked.iter().filter( |name| !refused.contains( name ) ).cloned().collect();
				Open { default: moves.first().unwrap_or( &ranked[ 0 ] ).clone() , moves , again: false }
			}
		} )
	}

	/// The question the game answered last by itself, while a late answer can
	/// still reach it.
	pub fn late_question( &self , user_id: u64 ) -> Option<&str> {
		self.asking.last.as_ref().filter( |last| last.user_id == user_id ).map( |last| last.question.as_str() )
	}

	fn make( &mut self , seat: usize , name: &str ) -> Result<()> {
		let state = self.state_mut()?;
		let before = state.version;
		engine::apply( state , &mut SystemDice , seat , action_of( name )? ).map_err( rule )?;
		self.after_move( before );
		Ok( () )
	}
}

/// Takes a yes, a no or a silence for the question that is open.
pub fn answer( tx: &Tx , id: &str , user_id: u64 , reply: Reply ) -> Result<Answered> {
	let settings = voice::settings( tx , user_id )?;
	let ask_roll = settings.asks_roll();
	let roll_no = settings.style_at( id ).roll_no;
	let mut by_game = None;
	let mut is_asked = false;
	let game = change( tx , id , |game| {
		let seat = game.seated( user_id )?;
		game.must_run()?;
		if reply.version != game.version() {
			return Err( conflict( "the game has moved on: get the questions again" ).with( "version" , game.version() ).into() );
		}
		let open = game.open_questions( user_id , ask_roll ).ok_or_else( || conflict( "no question is open for you" ) )?;
		is_asked = !open.moves.is_empty();
		// With rolling not asked about, only the default is left to send.
		let question = open.moves.first().unwrap_or( &open.default ).clone();
		if reply.question != question {
			return Err( conflict( "that is not the question being asked" ).with( "move" , question ).into() );
		}
		if reply.answer == Answer::Silence && is_asked && !reply.may_default && settings.mode_now() == Mode::NoLimit {
			return Err( conflict( "there is no time limit now: ask again, and wait for the player" ).into() );
		}
		if game.asking.version != reply.version {
			( game.asking.version , game.asking.refused ) = ( reply.version , Vec::new() );
		}
		match ( reply.answer , question.as_str() ) {
			( Answer::Yes , name ) => {
				game.asking.last = None;
				game.make( seat , name )
			}
			( Answer::No , "buy" ) => {
				game.asking.last = None;
				game.make( seat , "pass" )
			}
			( Answer::No , "roll" ) => {
				game.asking.last = None;
				if roll_no == RollNo::AskAgain {
					return Ok( () );
				}
				game.asking.refused.push( question );
				if game.asking.refused.len() >= ROLL_REFUSALS {
					game.asking.refused.clear();
					game.paused = true;
				}
				Ok( () )
			}
			( Answer::No , _ ) => {
				game.asking.last = None;
				game.asking.refused.push( question );
				let left = game.open_questions( user_id , ask_roll ).filter( |open| open.moves.is_empty() );
				if let Some( open ) = left {
					game.make( seat , &open.default )?;
					by_game = Some( open.default );
				}
				Ok( () )
			}
			( Answer::Silence , _ ) => {
				game.make( seat , &open.default )?;
				let made = game.version();
				game.asking.last = is_asked.then( || Defaulted { user_id , version: reply.version , made , question , did: open.default.clone() } );
				by_game = Some( open.default );
				Ok( () )
			}
			( Answer::LateYes | Answer::LateNo , _ ) => Err( invalid_field( "answer" , "answer must be yes, no or default" ).into() ),
		}
	} )?;
	if is_asked && !game.practice {
		voice::record( tx , user_id , entry( id , &reply , reply.answer ) )?;
	}
	Ok( Answered { game , by_game } )
}

fn entry( id: &str , reply: &Reply , answer: Answer ) -> Entry {
	Entry {
		at: Time::now(),
		game: id.to_string(),
		kind: parts( reply.question ).0.to_string(),
		wording: reply.wording,
		answer,
		by: reply.by,
		ms: reply.ms,
		heard: reply.heard.to_string(),
		prompted: reply.prompted,
		how: reply.how,
	}
}

/// Takes an answer that came after the game had made its default move. It goes
/// back and uses it when only computers have moved since. A roll stays as it
/// is: going back would throw the die again.
pub fn late_answer( tx: &Tx , id: &str , user_id: u64 , by_name: &str , yes: bool , by: Answerer , ms: Option<u32> ) -> Result<Game> {
	let mut asked = String::new();
	let game = change( tx , id , |game| {
		let seat = game.seated( user_id )?;
		let last = game.asking.last.take().filter( |last| last.user_id == user_id );
		let last = last.ok_or_else( || conflict( "the game has made no move for you that can still change" ) )?;
		asked.clone_from( &last.question );
		let wanted = match parts( &last.question ) {
			( "roll" , _ ) => return Ok( () ),
			( "buy" , _ ) => if yes { "buy" } else { "pass" }.to_string(),
			_ if yes => last.question.clone(),
			_ => {
				let earlier = history::state_at( tx , &game.id , last.version )?;
				let other = engine::ranked( &earlier ).into_iter().map( |at| format!( "place_{at}" ) ).find( |name| *name != last.question );
				other.unwrap_or_else( || last.did.clone() )
			}
		};
		if wanted == last.did {
			return Ok( () );
		}
		// With another person's move in between, the answer only makes the wait longer.
		if !only_computers_since( tx , game , last.made )? {
			return Ok( () );
		}
		game.replay_from( tx , last.version , by_name )?;
		game.make( seat , &wanted )
	} )?;
	let answer = if yes { Answer::LateYes } else { Answer::LateNo };
	let reply = Reply { version: 0 , question: &asked , answer , by , ms , wording: 0 , heard: "" , prompted: false , how: None , may_default: false };
	if !game.practice {
		voice::record( tx , user_id , entry( id , &reply , answer ) )?;
	}
	Ok( game )
}

/// Whether every version after `made` is a computer's move.
fn only_computers_since( tx: &Tx , game: &Game , made: u64 ) -> Result<bool> {
	let computer = |state: &State , seat: Option<usize>| seat.is_none_or( |seat| state.is_computer( seat ) );
	let Some( state ) = &game.state else { return Ok( false ) };
	Ok( history::steps( tx , &game.id )?.iter().filter( |step| step.version > made ).all( |step| {
		// A version's first line says who moved, or that it was no move at all.
		step.log.first().is_some_and( |line| computer( state , line.seat ) && [ "rolled" , "free_stall" , "bought" ].contains( &line.kind.as_str() ) )
	} ) )
}
