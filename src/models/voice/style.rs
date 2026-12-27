//! How the game speaks to a player: the name it says, its own words, and its
//! tone. A change is kept from now on, or holds for one table until somebody
//! keeps or drops it.

use macros::schema;
use serde::{ Deserialize , Serialize };

use crate::errors::{ Refusal , invalid_field };

#[schema( name = "VoiceEnergy" )]
pub enum Energy {
	Calm,
	Warm,
	Excited,
}

/// How much the game cheers the player on.
#[schema( name = "VoiceEncouragement" )]
pub enum Encouragement {
	/// Only plain questions, and no praise.
	None,
	/// A plain question first. The others now and then, and when no answer came.
	Some,
	/// The others often, and one more ask.
	ALot,
}

/// The way a question is put.
#[schema( name = "VoiceManner" )]
pub enum Manner {
	/// "Want to roll?"
	Ask,
	/// "You want to roll, right?"
	Lead,
	/// "Remember, it's your turn! Say yes to roll!"
	Remind,
	/// "You can do it! Say yes!"
	Cheer,
	/// A different one of these each time.
	Mix,
}

/// How the player answers.
#[schema( name = "VoicePlayer" )]
pub enum PlayerType {
	/// Says a yes or a no and means it.
	Clear,
	/// Says words many times over, so a word is often no answer.
	Repeats,
	/// Answers with sounds or signs.
	Sounds,
}

/// What a no to rolling does. A roll is the only move then, so it changes nothing by itself.
#[schema( name = "VoiceRollNo" )]
pub enum RollNo {
	/// The game asks again, every time.
	AskAgain,
	/// The first no asks again, and the second one pauses the game.
	Pause,
}

/// How the game speaks, with everything decided.
#[derive( PartialEq , Eq )]
#[schema( name = "VoiceStyle" )]
pub struct Style {
	/// The name the game says, or empty for the account's own.
	pub name: String,
	/// The hello before a question, or empty for the game's own.
	pub hello: String,
	/// What the game says to an answer, or empty for the game's own.
	pub praise: String,
	/// The question about rolling, or empty for the game's own.
	pub ask_roll_words: String,
	/// The question about a free stall, or empty for the game's own.
	pub ask_place_words: String,
	pub energy: Energy,
	pub encouragement: Encouragement,
	/// How questions are put. A real choice, such as where a free stall goes, is always a plain question.
	pub style: Manner,
	/// Very short sentences, one fact at a time.
	pub simple: bool,
	pub player: PlayerType,
	pub roll_no: RollNo,
}

/// Some of a style; what is left out stays.
#[derive( Default , PartialEq , Eq )]
#[schema( name = "VoiceStyleChange" )]
pub struct Change {
	/// The name to say, such as a first name, up to 40 characters. Empty goes back to the account's own.
	#[field( omit , max_length = 40 , error = "name must be at most 40 characters" )]
	pub name: Option<String>,
	/// The hello before a question, such as "Hey {name}!", up to 80 characters. Empty goes back to the game's own.
	#[field( omit , max_length = 80 , error = "hello must be at most 80 characters" )]
	pub hello: Option<String>,
	/// What to say to an answer, such as "I heard you!", up to 80 characters. Empty goes back to the game's own.
	#[field( omit , max_length = 80 , error = "praise must be at most 80 characters" )]
	pub praise: Option<String>,
	/// The question about rolling, such as "Want to roll?", up to 160 characters. The hello and "Your turn!"
	/// come before it, unless it has {name} in it. Empty goes back to the game's own.
	#[field( omit , max_length = 160 , error = "ask_roll_words must be at most 160 characters" )]
	pub ask_roll_words: Option<String>,
	/// The question about a free stall, such as "{name}, do you want the {space}?", up to 160 characters. It
	/// must have {space} in it. Empty goes back to the game's own.
	#[field( omit , max_length = 160 , error = "ask_place_words must be at most 160 characters" )]
	pub ask_place_words: Option<String>,
	#[field( omit )]
	pub energy: Option<Energy>,
	#[field( omit )]
	pub encouragement: Option<Encouragement>,
	/// How questions are put: ask, lead, remind, cheer, or mix for a different one each time.
	#[field( omit )]
	pub style: Option<Manner>,
	/// Very short sentences, one fact at a time. On unless it is turned off.
	#[field( omit )]
	pub simple: Option<bool>,
	/// How the player answers. A new one also sets roll_no: ask_again for repeats, pause for the others.
	#[field( omit )]
	pub player: Option<PlayerType>,
	#[field( omit )]
	pub roll_no: Option<RollNo>,
}

/// A change that holds at one table only.
#[derive( Debug , Clone , Serialize , Deserialize )]
pub struct ForGame {
	pub game_id: String,
	pub change: Change,
}

impl Change {
	/// Trims the texts and refuses ones the game could not say.
	pub fn clean( mut self ) -> Result<Change , Refusal> {
		let texts = [
			( "name" , &mut self.name , [].as_slice() ),
			( "hello" , &mut self.hello , &[ "name" ] ),
			( "praise" , &mut self.praise , &[ "name" ] ),
			( "ask_roll_words" , &mut self.ask_roll_words , &[ "name" ] ),
			( "ask_place_words" , &mut self.ask_place_words , &[ "name" , "space" ] ),
		];
		for ( field , text , known ) in texts {
			let Some( text ) = text else { continue };
			*text = text.split_whitespace().collect::<Vec<_>>().join( " " );
			let bare = known.iter().fold( text.clone() , |bare , name| bare.replace( &format!( "{{{name}}}" ) , "" ) );
			if bare.contains( [ '{' , '}' ] ) {
				let list: Vec<String> = known.iter().map( |name| format!( "{{{name}}}" ) ).collect();
				let may = if list.is_empty() { "no { or }".to_string() } else { format!( "only {} in braces" , list.join( " and " ) ) };
				return Err( invalid_field( field , format!( "{field} may have {may}" ) ) );
			}
			if text.is_empty() {
				continue;
			}
			if field.starts_with( "ask_" ) && !text.contains( '?' ) {
				return Err( invalid_field( field , format!( "{field} must be a question, with a ? in it" ) ) );
			}
			if field == "ask_place_words" && !text.contains( "{space}" ) {
				return Err( invalid_field( field , "ask_place_words must have {space} in it" ) );
			}
		}
		Ok( self )
	}

	/// Lays a later change over this one.
	pub fn take( &mut self , later: Change ) {
		// What a no does follows from the player, until it is chosen again.
		if later.player.is_some() {
			self.roll_no = None;
		}
		fn lay<T>( now: &mut Option<T> , later: Option<T> ) {
			if later.is_some() {
				*now = later;
			}
		}
		lay( &mut self.name , later.name );
		lay( &mut self.hello , later.hello );
		lay( &mut self.praise , later.praise );
		lay( &mut self.ask_roll_words , later.ask_roll_words );
		lay( &mut self.ask_place_words , later.ask_place_words );
		lay( &mut self.energy , later.energy );
		lay( &mut self.encouragement , later.encouragement );
		lay( &mut self.style , later.style );
		lay( &mut self.simple , later.simple );
		lay( &mut self.player , later.player );
		lay( &mut self.roll_no , later.roll_no );
	}

	/// Lets go of everything a later change says.
	pub fn yield_to( &mut self , later: &Change ) {
		fn drop<T>( now: &mut Option<T> , later: &Option<T> ) {
			if later.is_some() {
				*now = None;
			}
		}
		drop( &mut self.name , &later.name );
		drop( &mut self.hello , &later.hello );
		drop( &mut self.praise , &later.praise );
		drop( &mut self.ask_roll_words , &later.ask_roll_words );
		drop( &mut self.ask_place_words , &later.ask_place_words );
		drop( &mut self.energy , &later.energy );
		drop( &mut self.encouragement , &later.encouragement );
		drop( &mut self.style , &later.style );
		drop( &mut self.simple , &later.simple );
		drop( &mut self.roll_no , &later.roll_no );
		if later.player.is_some() {
			( self.player , self.roll_no ) = ( None , None );
		}
	}

	pub fn decided( self ) -> Style {
		let player = self.player.unwrap_or( PlayerType::Clear );
		let usual = if player == PlayerType::Repeats { RollNo::AskAgain } else { RollNo::Pause };
		Style {
			name: self.name.unwrap_or_default(),
			hello: self.hello.unwrap_or_default(),
			praise: self.praise.unwrap_or_default(),
			ask_roll_words: self.ask_roll_words.unwrap_or_default(),
			ask_place_words: self.ask_place_words.unwrap_or_default(),
			energy: self.energy.unwrap_or( Energy::Warm ),
			encouragement: self.encouragement.unwrap_or( Encouragement::Some ),
			style: self.style.unwrap_or( Manner::Mix ),
			simple: self.simple.unwrap_or( true ),
			player,
			roll_no: self.roll_no.unwrap_or( usual ),
		}
	}
}

#[cfg( test )]
mod tests {
	use super::*;

	#[test]
	fn a_later_change_lies_over_the_earlier_one() {
		let mut kept = Change { name: Some( "Bee".into() ) , energy: Some( Energy::Calm ) , ..Change::default() };
		kept.take( Change { energy: Some( Energy::Excited ) , ..Change::default() } );
		let style = kept.clone().decided();
		assert_eq!( ( style.name.as_str() , style.energy , style.simple ) , ( "Bee" , Energy::Excited , true ) );
		kept.take( Change { name: Some( String::new() ) , ..Change::default() } );
		assert_eq!( kept.decided().name , "" );
	}

	#[test]
	fn what_a_no_does_follows_the_player_until_it_is_chosen() {
		let player = |player| Change { player: Some( player ) , ..Change::default() };
		let mut kept = player( PlayerType::Repeats );
		assert_eq!( kept.clone().decided().roll_no , RollNo::AskAgain );
		kept.take( Change { roll_no: Some( RollNo::Pause ) , ..Change::default() } );
		assert_eq!( kept.clone().decided().roll_no , RollNo::Pause );
		kept.take( player( PlayerType::Repeats ) );
		assert_eq!( kept.decided().roll_no , RollNo::AskAgain );
		assert_eq!( Change::default().decided().roll_no , RollNo::Pause );
	}

	#[test]
	fn texts_the_game_cannot_say_are_refused() {
		let roll = |text: &str| Change { ask_roll_words: Some( text.into() ) , ..Change::default() }.clean();
		let place = |text: &str| Change { ask_place_words: Some( text.into() ) , ..Change::default() }.clean();
		assert_eq!( roll( "  Want to   roll? " ).unwrap().ask_roll_words.unwrap() , "Want to roll?" );
		assert!( roll( "" ).is_ok() && roll( "{name}, roll?" ).is_ok() );
		assert!( roll( "Roll the die." ).is_err() && roll( "Roll at {space}?" ).is_err() && roll( "Roll {?" ).is_err() );
		assert!( place( "The {space}, {name}?" ).is_ok() && place( "Put it here?" ).is_err() );
		assert!( Change { name: Some( "{name}".into() ) , ..Change::default() }.clean().is_err() );
	}
}
