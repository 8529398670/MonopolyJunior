//! How a person wants the table to look, move and sound, kept on their
//! account. It changes nothing for the others at a table.

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::User;
use crate::db::{ Tx , USERS };
use crate::errors::{ Result , not_found };

/// Whether a space is deeper than it is wide, like a printed board's.
#[schema( name = "BoardShape" )]
pub enum Shape {
	Long,
	Square,
}

/// How a space is cut.
#[schema( name = "BoardEdges" )]
pub enum Edges {
	Straight,
	/// Cards with round corners, a little apart.
	Rounded,
}

/// Where the color of a pair goes on its spaces.
#[schema( name = "BoardBand" )]
pub enum Band {
	/// Toward the middle of the board, like a printed board's.
	Inner,
	/// Along the top of every space.
	Top,
}

/// What the board lies on.
#[schema( name = "BoardGround" )]
pub enum Ground {
	Quiet,
	/// The board's own colors, with a path under the spaces.
	Colorful,
}

/// What is in the middle of the board.
#[schema( name = "BoardMiddle" )]
pub enum Middle {
	/// The drawings, pale.
	Sketch,
	Drawings,
	/// The board's own picture, or the drawings where it has none.
	Picture,
	Empty,
}

/// How much moves on the board.
#[schema( name = "BoardMotion" )]
pub enum Motion {
	Full,
	/// The die rocks instead of tumbling, and one coin flies instead of five.
	Gentle,
	/// Nothing rocks, hops, flies or flashes: things fade, and players glide to their new space.
	Soft,
	/// Players appear on their new space, and nothing else moves.
	None,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
#[serde( default )]
pub struct PlaySettings {
	pub shape: Shape,
	pub edges: Edges,
	pub band: Band,
	/// With the color toward the middle, keep what is on the top row upright instead of upside down.
	pub upright_top: bool,
	pub ground: Ground,
	pub middle: Middle,
	/// Show pictures on the spaces somebody can own as part of a pair.
	pub property_pictures: bool,
	/// Show pictures on all the other spaces.
	pub other_pictures: bool,
	/// Show the names on the spaces where there is room.
	pub names: bool,
	/// Show what each space costs.
	pub prices: bool,
	/// Show a coin beside each price.
	pub coins: bool,
	/// Show each pair's symbol on its color.
	pub symbols: bool,
	/// Give the special spaces, such as the corners, a color of their own.
	pub tints: bool,
	/// Leave the players off the bar across the top; the side panel still lists them.
	pub hide_players: bool,
	pub motion: Motion,
	/// Play sound effects.
	pub sound: bool,
}

impl Default for PlaySettings {
	fn default() -> PlaySettings {
		PlaySettings {
			shape: Shape::Long,
			edges: Edges::Straight,
			band: Band::Inner,
			upright_top: true,
			ground: Ground::Quiet,
			middle: Middle::Sketch,
			property_pictures: true,
			other_pictures: true,
			names: true,
			prices: true,
			coins: false,
			symbols: false,
			tints: false,
			hide_players: false,
			motion: Motion::Full,
			sound: true,
		}
	}
}

pub fn change( tx: &Tx , user_id: u64 , change: impl FnOnce( &mut PlaySettings ) ) -> Result<PlaySettings> {
	let user = tx.update::<User>( USERS , user_id , |user| {
		change( &mut user.play );
		Ok( () )
	} )?;
	super::mirrors::settings_changed( tx , user_id )?;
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
			play.shape = Shape::Square;
			play.property_pictures = false;
			play.sound = false;
			play.hide_players = true;
			play.upright_top = false;
		} ) ).unwrap();
		let ( ann , bob ) = store.read( |tx| Ok( ( users::require( tx , ann )?.play , users::require( tx , bob )?.play ) ) ).unwrap();
		assert!( matches!( ann.shape , Shape::Square ) && !ann.property_pictures && !ann.sound && ann.names && ann.hide_players && !ann.upright_top );
		assert!( matches!( bob.shape , Shape::Long ) && bob.property_pictures && bob.sound && !bob.hide_players && bob.upright_top );
	}

	#[test]
	fn what_was_never_chosen_is_the_default() {
		let old: User = serde_json::from_str( r#"{ "id": 4 , "play": { "look": "full" , "center": false , "sound": false } }"# ).unwrap();
		assert!( matches!( old.play.middle , Middle::Sketch ) && !old.play.sound && old.play.names && !old.play.hide_players && old.play.upright_top );
	}
}
