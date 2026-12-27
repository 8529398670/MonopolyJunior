//! What an account tells the voice agents that play for it: notes about the
//! player, and what an agent may do. An agent is any request signed with an
//! API key, over MCP or not. It reads all of this, and may write the notes
//! while that switch is on. It never changes the switches.

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::User;
use crate::db::{ Tx , USERS };
use crate::errors::{ Result , not_found };

/// The player's own notes for an agent. Any of them may be empty.
#[derive( Default , PartialEq , Eq )]
#[schema( name = "AgentNotes" )]
#[serde( default )]
pub struct Notes {
	/// The sounds, words or signs that mean yes.
	pub means_yes: String,
	/// The sounds, words or signs that mean no.
	pub means_no: String,
	/// What to call the player, and how to talk to them.
	pub talk: String,
	/// What cheers the player on.
	pub cheer: String,
	/// What to avoid.
	pub avoid: String,
	/// Anything else.
	pub other: String,
}

/// What an agent may do. The game refuses the rest. Sending the player's answers is always allowed.
#[derive( PartialEq , Eq )]
#[schema( name = "AgentMay" )]
#[serde( default )]
pub struct May {
	/// Change the pace, and the yes or no settings.
	pub pace: bool,
	/// Switch between the modes with set_voice_mode, as it goes.
	pub modes: bool,
	/// Save notes about the player with save_notes. It never changes these switches.
	pub notes: bool,
	/// Pause the game and go on.
	pub pause: bool,
	/// Undo and redo moves, and go back to an earlier one.
	pub undo: bool,
	/// Move without a yes or no question: game_move, set_autoplay and set_seat_bot.
	pub moves: bool,
	/// Open, start, end and change tables, and who sits at them.
	pub tables: bool,
	/// Send, edit and delete messages.
	pub chat: bool,
}

impl Default for May {
	fn default() -> May {
		May { pace: true , modes: true , notes: true , pause: true , undo: true , moves: true , tables: true , chat: true }
	}
}

#[derive( Debug , Clone , Default , Serialize , Deserialize )]
#[serde( default )]
pub struct AgentSettings {
	/// Goes up with every change, so an agent knows to read them again.
	pub version: u64,
	pub notes: Notes,
	pub may: May,
}

impl May {
	/// Whether an agent may call a route, by the route's own path. Everything
	/// else about tables counts as changing them, so a route added later is
	/// covered until it is named here.
	pub fn allows( &self , method: &str , path: &str ) -> bool {
		if method == "GET" {
			return true;
		}
		if path == "/api/voice/mode" {
			return self.modes;
		}
		if path == "/api/voice/notes" {
			return self.notes;
		}
		if path == "/api/voice" || path.starts_with( "/api/voice/" ) {
			return self.pace;
		}
		if path.starts_with( "/api/conversations/" ) {
			return self.chat || path.ends_with( "/read" );
		}
		if path == "/api/games" {
			return self.tables;
		}
		let Some( rest ) = path.strip_prefix( "/api/games/{id}/" ) else { return true };
		match rest.split( '/' ).next().unwrap_or_default() {
			"answer" | "late-answer" | "speaking" | "shown" => true,
			"pause" | "resume" => self.pause,
			"undo" | "redo" | "back" => self.undo,
			"move" | "autoplay" | "seat-bot" => self.moves,
			"messages" => self.chat,
			_ => self.tables,
		}
	}
}

pub fn change( tx: &Tx , user_id: u64 , change: impl FnOnce( &mut AgentSettings ) ) -> Result<AgentSettings> {
	let user = tx.update::<User>( USERS , user_id , |user| {
		let before = ( user.agent.notes.clone() , user.agent.may.clone() );
		change( &mut user.agent );
		if before != ( user.agent.notes.clone() , user.agent.may.clone() ) {
			user.agent.version += 1;
		}
		Ok( () )
	} )?;
	user.map( |user| user.agent ).ok_or_else( || not_found( "no such user" ).into() )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::http::Routes;
	use crate::models::credentials::test_support::{ account , store };
	use crate::models::{ Role , users };

	const NOTHING: May = May { pace: false , modes: false , notes: false , pause: false , undo: false , moves: false , tables: false , chat: false };

	#[test]
	fn each_switch_stops_its_own_routes_only() {
		let paths = [
			( "/api/voice/pace" , May { pace: true , ..NOTHING } ),
			( "/api/voice/mode" , May { modes: true , ..NOTHING } ),
			( "/api/voice/notes" , May { notes: true , ..NOTHING } ),
			( "/api/voice/style" , May { pace: true , ..NOTHING } ),
			( "/api/voice" , May { pace: true , ..NOTHING } ),
			( "/api/games/{id}/pause" , May { pause: true , ..NOTHING } ),
			( "/api/games/{id}/resume" , May { pause: true , ..NOTHING } ),
			( "/api/games/{id}/undo" , May { undo: true , ..NOTHING } ),
			( "/api/games/{id}/back" , May { undo: true , ..NOTHING } ),
			( "/api/games/{id}/move" , May { moves: true , ..NOTHING } ),
			( "/api/games/{id}/autoplay" , May { moves: true , ..NOTHING } ),
			( "/api/games/{id}/seat-bot" , May { moves: true , ..NOTHING } ),
			( "/api/games" , May { tables: true , ..NOTHING } ),
			( "/api/games/{id}/end" , May { tables: true , ..NOTHING } ),
			( "/api/games/{id}/bots/add" , May { tables: true , ..NOTHING } ),
			( "/api/games/{id}/messages/{seq}/edit" , May { chat: true , ..NOTHING } ),
			( "/api/conversations/{user_id}/messages" , May { chat: true , ..NOTHING } ),
		];
		for ( path , only ) in paths {
			assert!( Routes::declared().iter().any( |route| route.doc.op.path == path && route.doc.op.method == "POST" ) , "{path}" );
			assert!( only.allows( "POST" , path ) && May::default().allows( "POST" , path ) , "{path}" );
			assert!( !NOTHING.allows( "POST" , path ) , "{path}" );
		}
	}

	#[test]
	fn the_players_answers_and_reading_always_work() {
		for path in [ "/api/games/{id}/answer" , "/api/games/{id}/late-answer" , "/api/files" , "/api/account/theme" ] {
			assert!( NOTHING.allows( "POST" , path ) , "{path}" );
		}
		for path in [ "/api/games" , "/api/games/{id}/questions" , "/api/voice" ] {
			assert!( NOTHING.allows( "GET" , path ) , "{path}" );
		}
	}

	#[test]
	fn a_change_counts_once_and_stays_on_its_account() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let bob = account( &store , "Bob" , Role::User ).id;
		let set = |text: &str| store.write( |tx| change( tx , ann , |agent| agent.notes.means_yes = text.into() ) ).unwrap().version;
		assert_eq!( ( set( "buh" ) , set( "buh" ) , set( "mm" ) ) , ( 1 , 1 , 2 ) );
		let bob = store.read( |tx| users::require( tx , bob ) ).unwrap().agent;
		assert!( bob.version == 0 && bob.notes == Notes::default() && bob.may == May::default() );
	}
}
