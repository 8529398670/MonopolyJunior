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

/// How much the voice tells of the game.
#[schema( name = "VoiceNarration" )]
pub enum Narration {
	/// Every step of every player's move, with a small comment now and then.
	Lively,
	/// Every player's roll and the one thing that came of it.
	Short,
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
	/// Other names the player goes by. The game takes turns with them, one for each turn.
	pub nicknames: Vec<String>,
	/// Whether the account's own name takes turns with the nicknames. Without a nickname it is always said.
	pub say_account_name: bool,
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
	/// How much is told of the game. simple decides only how long the sentences are.
	pub narration: Narration,
	pub player: PlayerType,
	pub roll_no: RollNo,
}

/// Some of a style; what is left out stays.
#[derive( Default , PartialEq , Eq )]
#[schema( name = "VoiceStyleChange" )]
pub struct Change {
	/// The whole list of the player's nicknames, up to 10 of up to 40 characters each: other names the
	/// game says besides the account's own. To edit or remove one, send the list as it should be.
	#[field( omit , max_items = 10 , error = "nicknames must be at most 10 names" )]
	pub nicknames: Option<Vec<String>>,
	/// Whether the game says the account's own name too, and not only the nicknames. On unless it is
	/// turned off.
	#[field( omit )]
	pub say_account_name: Option<bool>,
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
	/// How much is told of the game: lively tells every step of every player, short only each roll and
	/// what came of it. lively unless it is changed.
	#[field( omit )]
	pub narration: Option<Narration>,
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

/// Changes a style that is kept, or only what holds at one table.
pub fn set( kept: &mut Change , game: &mut Option<ForGame> , change: Change , only_at: Option<&str> ) {
	let Some( game_id ) = only_at else {
		// It has to be heard at once, so the table's own change gives way.
		if let Some( here ) = game {
			here.change.yield_to( &change );
		}
		kept.take( change );
		return;
	};
	let mut here = game.take().filter( |here| here.game_id == game_id ).map( |here| here.change ).unwrap_or_default();
	here.take( change );
	*game = Some( ForGame { game_id: game_id.to_string() , change: here } );
}

/// Settles the change of one table: it holds from now on, or is gone.
pub fn settle( kept: &mut Change , game: &mut Option<ForGame> , keep: bool ) {
	if let Some( here ) = game.take().filter( |_| keep ) {
		kept.take( here.change );
	}
}

/// The most nicknames one player may have, and how long one may be.
const NICKNAMES: usize = 10;
const NICKNAME_LENGTH: usize = 40;

/// Trims the names and leaves out empty ones and ones that are there already.
pub fn clean_names( names: Vec<String> ) -> Result<Vec<String> , Refusal> {
	let mut clean: Vec<String> = Vec::new();
	for name in names {
		let name = name.split_whitespace().collect::<Vec<_>>().join( " " );
		if name.contains( [ '{' , '}' ] ) {
			return Err( invalid_field( "nicknames" , "nicknames may have no { or }" ) );
		}
		if name.chars().count() > NICKNAME_LENGTH {
			return Err( invalid_field( "nicknames" , format!( "nicknames must be at most {NICKNAME_LENGTH} characters each" ) ) );
		}
		if !name.is_empty() && clean.iter().all( |had| had.to_lowercase() != name.to_lowercase() ) {
			clean.push( name );
		}
	}
	if clean.len() > NICKNAMES {
		return Err( invalid_field( "nicknames" , format!( "nicknames must be at most {NICKNAMES} names" ) ) );
	}
	Ok( clean )
}

impl Style {
	/// Every name the game may say to this player, never none.
	pub fn names( &self , account: &str ) -> Vec<String> {
		let own = ( self.say_account_name || self.nicknames.is_empty() ).then( || account.to_string() );
		let others = self.nicknames.iter().filter( |name| own.is_none() || name.to_lowercase() != account.to_lowercase() );
		own.iter().chain( others ).cloned().collect()
	}

	/// The name to say in one round: they take turns.
	pub fn name_in( &self , account: &str , round: u32 ) -> String {
		let mut names = self.names( account );
		names.swap_remove( round as usize % names.len() )
	}
}

impl Change {
	/// Trims the texts and refuses ones the game could not say.
	pub fn clean( mut self ) -> Result<Change , Refusal> {
		let texts = [
			( "hello" , &mut self.hello , [ "name" ].as_slice() ),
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
				return Err( invalid_field( field , format!( "{field} may have only {} in braces" , list.join( " and " ) ) ) );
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
		self.nicknames = self.nicknames.map( clean_names ).transpose()?;
		Ok( self )
	}

	/// The first field in it that says something about the player or the game,
	/// and so is the same for every agent. The rest is an agent's own tone.
	pub fn shared_field( &self ) -> Option<&'static str> {
		let shared = [
			( "nicknames" , self.nicknames.is_some() ),
			( "say_account_name" , self.say_account_name.is_some() ),
			( "hello" , self.hello.is_some() ),
			( "praise" , self.praise.is_some() ),
			( "ask_roll_words" , self.ask_roll_words.is_some() ),
			( "ask_place_words" , self.ask_place_words.is_some() ),
			( "player" , self.player.is_some() ),
			( "roll_no" , self.roll_no.is_some() ),
		];
		shared.into_iter().find( |( _ , is_set )| *is_set ).map( |( field , _ )| field )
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
		lay( &mut self.nicknames , later.nicknames );
		lay( &mut self.say_account_name , later.say_account_name );
		lay( &mut self.hello , later.hello );
		lay( &mut self.praise , later.praise );
		lay( &mut self.ask_roll_words , later.ask_roll_words );
		lay( &mut self.ask_place_words , later.ask_place_words );
		lay( &mut self.energy , later.energy );
		lay( &mut self.encouragement , later.encouragement );
		lay( &mut self.style , later.style );
		lay( &mut self.simple , later.simple );
		lay( &mut self.narration , later.narration );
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
		drop( &mut self.nicknames , &later.nicknames );
		drop( &mut self.say_account_name , &later.say_account_name );
		drop( &mut self.hello , &later.hello );
		drop( &mut self.praise , &later.praise );
		drop( &mut self.ask_roll_words , &later.ask_roll_words );
		drop( &mut self.ask_place_words , &later.ask_place_words );
		drop( &mut self.energy , &later.energy );
		drop( &mut self.encouragement , &later.encouragement );
		drop( &mut self.style , &later.style );
		drop( &mut self.simple , &later.simple );
		drop( &mut self.narration , &later.narration );
		drop( &mut self.roll_no , &later.roll_no );
		if later.player.is_some() {
			( self.player , self.roll_no ) = ( None , None );
		}
	}

	pub fn decided( self ) -> Style {
		let player = self.player.unwrap_or( PlayerType::Clear );
		let usual = if player == PlayerType::Repeats { RollNo::AskAgain } else { RollNo::Pause };
		Style {
			nicknames: self.nicknames.unwrap_or_default(),
			say_account_name: self.say_account_name.unwrap_or( true ),
			hello: self.hello.unwrap_or_default(),
			praise: self.praise.unwrap_or_default(),
			ask_roll_words: self.ask_roll_words.unwrap_or_default(),
			ask_place_words: self.ask_place_words.unwrap_or_default(),
			energy: self.energy.unwrap_or( Energy::Warm ),
			encouragement: self.encouragement.unwrap_or( Encouragement::Some ),
			style: self.style.unwrap_or( Manner::Mix ),
			simple: self.simple.unwrap_or( true ),
			narration: self.narration.unwrap_or( Narration::Lively ),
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
		let mut kept = Change { nicknames: Some( vec![ "Bee".into() ] ) , energy: Some( Energy::Calm ) , ..Change::default() };
		kept.take( Change { energy: Some( Energy::Excited ) , ..Change::default() } );
		let style = kept.clone().decided();
		assert_eq!( ( style.nicknames.join( "," ).as_str() , style.energy , style.simple ) , ( "Bee" , Energy::Excited , true ) );
		kept.take( Change { nicknames: Some( vec![] ) , ..Change::default() } );
		assert!( kept.decided().nicknames.is_empty() );
	}

	#[test]
	fn the_names_take_turns() {
		let style = |names: &[ &str ] , own: bool| {
			let nicknames = Some( names.iter().map( |name| name.to_string() ).collect() );
			Change { nicknames , say_account_name: Some( own ) , ..Change::default() }.clean().unwrap().decided()
		};
		let said = |style: &Style| ( 1..=4 ).map( |round| style.name_in( "Queen" , round ) ).collect::<Vec<_>>().join( " " );
		assert_eq!( said( &style( &[ "Bee" ] , true ) ) , "Bee Queen Bee Queen" );
		assert_eq!( said( &style( &[ "Bee" ] , false ) ) , "Bee Bee Bee Bee" );
		assert_eq!( said( &style( &[ " Bee" , "bee" , "" , "queen" , "Bumble" ] , true ) ) , "Bee Bumble Queen Bee" );
		// With no other name, the account's own is the one left.
		assert_eq!( said( &style( &[] , false ) ) , "Queen Queen Queen Queen" );
		assert_eq!( said( &Change::default().decided() ) , "Queen Queen Queen Queen" );
	}

	#[test]
	fn a_style_stored_with_one_name_opens() {
		let change: Change = serde_json::from_str( r#"{"name":"","energy":"calm"}"# ).unwrap();
		assert_eq!( change.decided().energy , Energy::Calm );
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
		assert!( clean_names( vec![ "{name}".into() ] ).is_err() && clean_names( vec![ "b".repeat( 41 ) ] ).is_err() );
		assert!( clean_names( ( 0..11 ).map( |n| n.to_string() ).collect() ).is_err() );
	}
}
