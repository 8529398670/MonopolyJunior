//! How a person wants the table to look, move and sound, kept on their
//! account. It changes nothing for the others at a table.

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::User;
use crate::db::{ Tx , USERS };
use crate::errors::{ Result , not_found };

/// How the board looks.
#[schema( name = "BoardLook" )]
pub enum Look {
	/// Every picture and symbol there is.
	Full,
	/// Light drawings and plain spaces.
	Minimal,
	/// The same with spaces deeper than they are wide, like a printed board's.
	MinimalLong,
}

/// How much moves on the board.
#[schema( name = "BoardMotion" )]
pub enum Motion {
	Full,
	/// The die rocks instead of tumbling, and one coin flies instead of five.
	Gentle,
	/// Players appear on their new space, and nothing else moves.
	None,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
#[serde( default )]
pub struct PlaySettings {
	pub look: Look,
	/// Whether the middle of the board has its picture or drawings.
	pub center: bool,
	/// Whether the spaces show their names where there is room.
	pub names: bool,
	pub motion: Motion,
	pub sound: bool,
}

impl Default for PlaySettings {
	fn default() -> PlaySettings {
		PlaySettings { look: Look::MinimalLong , center: true , names: true , motion: Motion::Full , sound: true }
	}
}

pub fn change( tx: &Tx , user_id: u64 , change: impl FnOnce( &mut PlaySettings ) ) -> Result<PlaySettings> {
	let user = tx.update::<User>( USERS , user_id , |user| {
		change( &mut user.play );
		Ok( () )
	} )?;
	user.map( |user| user.play ).ok_or_else( || not_found( "no such user" ).into() )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::models::credentials::test_support::{ account , store };
	use crate::models::{ Role , users };

	#[test]
	fn each_account_has_its_own() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let bob = account( &store , "Bob" , Role::User ).id;
		store.write( |tx| change( tx , ann , |play| {
			play.look = Look::Full;
			play.sound = false;
		} ) ).unwrap();
		let ( ann , bob ) = store.read( |tx| Ok( ( users::require( tx , ann )?.play , users::require( tx , bob )?.play ) ) ).unwrap();
		assert!( matches!( ann.look , Look::Full ) && !ann.sound && ann.names );
		assert!( matches!( bob.look , Look::MinimalLong ) && bob.sound );
	}

	#[test]
	fn what_was_never_chosen_is_the_default() {
		let old: User = serde_json::from_str( r#"{ "id": 4 , "play": { "sound": false } }"# ).unwrap();
		assert!( matches!( old.play.look , Look::MinimalLong ) && !old.play.sound && old.play.center );
	}
}
