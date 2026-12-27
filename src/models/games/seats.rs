//! Who sits where, once a table is open: taking a player out of a lobby,
//! handing a seat to a bot and back, and asking for a bot's seat.

use macros::schema;

use super::{ By , Game , Status , change , host_change };
use crate::db::Tx;
use crate::errors::{ Result , conflict , not_found };
use crate::models::users;

/// Someone who would like to play on for a computer player.
#[schema( name = "SeatRequest" )]
pub struct SeatRequest {
	pub user_id: u64,
	pub name: String,
	/// The seat they asked for, counted from 0.
	pub seat: usize,
}

impl Game {
	/// The requests that can still be answered.
	pub fn open_requests( &self ) -> Vec<SeatRequest> {
		if self.status != Status::Playing {
			return Vec::new();
		}
		self.requests.iter().filter( |request| self.check_free( request.seat , request.user_id ).is_ok() ).cloned().collect()
	}

	/// Whether this person could have the seat: a bot's, and not kept for
	/// somebody else who had it before.
	fn check_free( &self , seat: usize , user_id: u64 ) -> Result<()> {
		if self.seat_of( user_id ).is_some() {
			return Err( conflict( "you are already seated in this game" ).into() );
		}
		let taken = self.seats.get( seat ).ok_or_else( || not_found( "there is no such seat" ) )?;
		if !taken.bot {
			return Err( conflict( "that seat is not played by a bot" ).into() );
		}
		if taken.human.is_some_and( |human| human != user_id ) {
			return Err( conflict( "that seat is kept for the person who had it" ).into() );
		}
		Ok( () )
	}

	fn give_seat( &mut self , seat: usize , user_id: u64 , name: String ) -> Result<()> {
		self.check_free( seat , user_id )?;
		let taken = &mut self.seats[ seat ];
		( taken.user_id , taken.bot , taken.human ) = ( user_id , false , None );
		taken.level.clear();
		taken.name.clone_from( &name );
		self.requests.retain( |request| request.seat != seat && request.user_id != user_id );
		self.state_mut()?.take_seat( seat , user_id , &name );
		Ok( () )
	}
}

/// Takes a person out of a lobby.
pub fn remove_player( tx: &Tx , id: &str , by: &By , user_id: u64 ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		game.must_be( Status::Lobby )?;
		if user_id == game.host_id {
			return Err( conflict( "the host cannot be removed" ).into() );
		}
		let seat = game.seat_of( user_id ).filter( |seat| !game.seats[ *seat ].bot );
		game.seats.remove( seat.ok_or_else( || not_found( "there is no such player at this table" ) )? );
		Ok( () )
	} )
}

/// Asks the host for a bot's seat in a game being played. The host gets one
/// at once.
pub fn ask_seat( tx: &Tx , id: &str , user_id: u64 , seat: usize ) -> Result<Game> {
	let name = users::require( tx , user_id )?.display_name;
	change( tx , id , |game| {
		game.must_be( Status::Playing )?;
		game.check_free( seat , user_id )?;
		if game.host_id == user_id {
			return game.give_seat( seat , user_id , name );
		}
		game.requests.retain( |request| request.user_id != user_id );
		game.requests.push( SeatRequest { user_id , name , seat } );
		Ok( () )
	} )
}

pub fn cancel_ask( tx: &Tx , id: &str , user_id: u64 ) -> Result<Game> {
	change( tx , id , |game| {
		game.requests.retain( |request| request.user_id != user_id );
		Ok( () )
	} )
}

/// The host's answer to somebody who asked.
pub fn answer_seat( tx: &Tx , id: &str , by: &By , user_id: u64 , accept: bool ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		game.must_be( Status::Playing )?;
		let at = game.requests.iter().position( |request| request.user_id == user_id );
		let request = game.requests.remove( at.ok_or_else( || not_found( "they are not asking for a seat" ) )? );
		if accept {
			game.give_seat( request.seat , request.user_id , request.name )?;
		}
		Ok( () )
	} )
}

/// Hands a person's seat to a bot in the middle of a game, or gives it back.
pub fn set_seat_bot( tx: &Tx , id: &str , by: &By , seat: usize , bot: bool , by_name: &str ) -> Result<Game> {
	host_change( tx , id , by , |game| {
		game.must_be( Status::Playing )?;
		let bot_id = game.free_bot_id();
		let taken = game.seats.get_mut( seat ).ok_or_else( || not_found( "there is no such seat" ) )?;
		if bot {
			if taken.bot {
				return Err( conflict( "that seat is already played by a bot" ).into() );
			}
			taken.human = Some( std::mem::replace( &mut taken.user_id , bot_id ) );
			taken.level = "normal".into();
		} else {
			taken.user_id = taken.human.take().ok_or_else( || conflict( "nobody had that seat before the bot" ) )?;
			taken.level.clear();
		}
		taken.bot = bot;
		let ( user_id , level ) = ( taken.user_id , taken.level.clone() );
		game.requests.retain( |request| request.seat != seat );
		let state = game.state_mut()?;
		state.players[ seat ].level = level;
		state.set_seat_bot( seat , bot , user_id , by_name );
		Ok( () )
	} )
}
