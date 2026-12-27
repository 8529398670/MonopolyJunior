//! Undo, redo and going back to any move. Each puts the board back as an earlier version had it, as
//! one more version, so the history keeps everything. The host may, and
//! everyone seated when the host has let them.

use serde::{ Deserialize , Serialize };

use super::{ By , Game , Status , change , history , is_admin };
use crate::db::Tx;
use crate::engine::Phase;
use crate::errors::{ Result , code , conflict , forbidden };

/// How many moves back a game can go.
const DEPTH: usize = 1000;

#[derive( Debug , Clone , Default , Serialize , Deserialize )]
pub struct Undo {
	/// The versions the game as it stands is made of, oldest first.
	line: Vec<u64>,
	/// The versions undone, newest last. Any move clears it.
	redo: Vec<u64>,
	/// Stops the bots after an undo, or they would move again at once.
	pub held: bool,
}

impl Undo {
	pub fn moved( &mut self , before: u64 , after: u64 ) {
		if after == before {
			return;
		}
		self.line.push( after );
		if self.line.len() > DEPTH {
			self.line.remove( 0 );
		}
		self.redo.clear();
		self.held = false;
	}

	pub fn can_undo( &self ) -> bool {
		self.line.len() > 1
	}

	pub fn can_redo( &self ) -> bool {
		!self.redo.is_empty()
	}
}

impl Game {
	pub fn may_undo( &self , user_id: u64 ) -> bool {
		self.host_id == user_id || ( self.undo_all && self.seat_of( user_id ).is_some() )
	}

	fn go_to( &mut self , tx: &Tx , version: u64 , kind: &str , by_name: &str ) -> Result<()> {
		let earlier = history::state_at( tx , &self.id , version )?;
		let ( closing , ask_buy ) = ( self.closing , self.ask_buy );
		let state = self.state.as_mut().ok_or_else( || conflict( "this game is not being played" ) )?;
		state.rewind( earlier , kind , by_name );
		( state.closing , state.ask_buy ) = ( closing , ask_buy );
		self.status = if state.phase == Phase::Finished { Status::Finished } else { Status::Playing };
		self.undo.held = true;
		Ok( () )
	}

	/// Puts the board back as it stood at `version`, for another move to be
	/// made there at once.
	pub( super ) fn replay_from( &mut self , tx: &Tx , version: u64 , by_name: &str ) -> Result<()> {
		let at = self.undo.line.iter().position( |step| *step == version );
		let at = at.ok_or_else( || conflict( "that move is not in this game any more" ) )?;
		self.go_to( tx , version , "late" , by_name )?;
		self.undo.line.truncate( at + 1 );
		Ok( () )
	}
}

fn check( tx: &Tx , game: &Game , by: &By ) -> Result<()> {
	if game.may_undo( by.id() ) || is_admin( tx , by )? {
		return Ok( () );
	}
	Err( forbidden( code::FORBIDDEN , "only the host can undo and redo at this table" ).into() )
}

/// Takes back the latest move, whoever made it.
pub fn undo_move( tx: &Tx , id: &str , by: &By , by_name: &str ) -> Result<Game> {
	change( tx , id , |game| {
		check( tx , game , by )?;
		if !game.undo.can_undo() {
			return Err( conflict( "there is no move to undo" ).into() );
		}
		let back = game.undo.line[ game.undo.line.len() - 2 ];
		game.go_to( tx , back , "undo" , by_name )?;
		let undone = game.undo.line.pop();
		game.undo.redo.extend( undone );
		Ok( () )
	} )
}

/// Makes the move the latest undo took back again, just as it was.
pub fn redo_move( tx: &Tx , id: &str , by: &By , by_name: &str ) -> Result<Game> {
	change( tx , id , |game| {
		check( tx , game , by )?;
		let version = game.undo.redo.last().copied().ok_or_else( || conflict( "there is no move to redo" ) )?;
		game.go_to( tx , version , "redo" , by_name )?;
		game.undo.redo.pop();
		game.undo.line.push( version );
		Ok( () )
	} )
}

/// Puts the board back as it stood after any move in the history. Redo walks
/// forward again, unless that move had itself been undone.
pub fn go_back( tx: &Tx , id: &str , by: &By , by_name: &str , version: u64 ) -> Result<Game> {
	change( tx , id , |game| {
		check( tx , game , by )?;
		if game.undo.line.is_empty() {
			return Err( conflict( "this game was ended, so it cannot go back" ).into() );
		}
		if version == game.version() {
			return Err( conflict( "the game is at that move now" ).into() );
		}
		game.go_to( tx , version , "back" , by_name )?;
		match game.undo.line.iter().position( |step| *step == version ) {
			Some( at ) => {
				let undone = game.undo.line.split_off( at + 1 );
				game.undo.redo.extend( undone.into_iter().rev() );
			}
			None => {
				game.undo.line.push( game.version() );
				game.undo.redo.clear();
			}
		}
		Ok( () )
	} )
}

/// Lets the game go on after an undo or a pause. Anyone seated may, so a table never
/// waits for one person.
pub fn resume( tx: &Tx , id: &str , user_id: u64 ) -> Result<Game> {
	change( tx , id , |game| {
		if game.host_id != user_id {
			game.seated( user_id )?;
		}
		( game.undo.held , game.paused ) = ( false , false );
		Ok( () )
	} )
}
