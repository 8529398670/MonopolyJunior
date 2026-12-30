//! The script: what the voice says when it is the player's turn, line after
//! line, and how long it waits after each one. It is the only place for both,
//! and the page, a live call and every agent follow it.
//!
//! After the last line the whole list comes again so many times, and then the
//! game makes the default move. Silence is never taken for a yes.

use std::time::{ Duration , Instant };

use macros::schema;

use crate::errors::{ Refusal , invalid_field };
use crate::language::Language;
use crate::speakers::Open;

/// The most lines a script may have, and how long a text may be.
const LINES: usize = 8;
const WORDS: usize = 300;
const WAITS: std::ops::RangeInclusive<u32> = 1..=300;
/// The waits after the lines of the game's own script, in seconds. Its words
/// are `voice.script` in language.yaml.
const USUAL_WAITS: [ u32; 4 ] = [ 6 , 15 , 20 , 25 ];
const USUAL_REPEATS: u32 = 3;
/// How long a sound may hold back the next line.
pub const HOLD_MS: u32 = 15_000;
/// After this long without an answer the helper sees a note.
pub const NOTE_MINUTES: u32 = 5;

/// One line, and the wait after it.
#[derive( PartialEq , Eq )]
#[schema( name = "ScriptLine" )]
pub struct Line {
	/// What to say about rolling, up to 300 characters. {name} is the player. "Want to roll?" follows
	/// when there is no question in it.
	pub roll: String,
	/// What to say before the question about a stall, or empty. The game adds that question itself, so it
	/// has no question and no "say yes" in it.
	#[serde( default )]
	pub stall: String,
	/// How long to wait for an answer after this line, in seconds, 1 to 300.
	pub wait_seconds: u32,
}

/// What the voice says when it is the player's turn, and how long it waits.
#[derive( PartialEq , Eq )]
#[schema( name = "Script" )]
pub struct Script {
	/// Said one after the other until there is an answer. The first one opens the turn.
	pub lines: Vec<Line>,
	/// How many times the whole list comes again before the game plays on by itself. 0 plays on after
	/// the last line.
	pub repeats: u32,
	/// What to say to a yes, or empty for the game's own cheers, a different one each time.
	#[serde( default )]
	pub yes_words: String,
	/// For a live call: what to say once repeated words that were no answer are over.
	#[serde( default )]
	pub heard_words: String,
	/// Whether the open game page asks by itself when the agent has gone quiet.
	pub backup: bool,
}

/// All pauses longer or shorter.
#[schema( name = "ScriptWaits" )]
pub enum Stretch {
	/// Every pause a quarter longer.
	More,
	/// Every pause a fifth shorter.
	Less,
}

/// Some of a script; what is left out stays.
#[derive( Default )]
#[schema( name = "ScriptChange" )]
pub struct Change {
	/// The whole list of lines, 1 to 8.
	#[field( omit , max_items = 8 , error = "lines must be at most 8" )]
	pub lines: Option<Vec<Line>>,
	/// How many times the whole list comes again before the game plays on, 0 to 20.
	#[field( omit , minimum = 0 , maximum = 20 , error = "repeats must be 0 to 20" )]
	pub repeats: Option<u32>,
	/// What to say to a yes, up to 300 characters. Empty goes back to the game's own cheers.
	#[field( omit , max_length = 300 , error = "yes_words must be at most 300 characters" )]
	pub yes_words: Option<String>,
	/// For a live call: what to say once repeated words that were no answer are over, up to 300
	/// characters. Empty goes back to the game's own.
	#[field( omit , max_length = 300 , error = "heard_words must be at most 300 characters" )]
	pub heard_words: Option<String>,
	/// Whether the open game page asks by itself when the agent has gone quiet.
	#[field( omit )]
	pub backup: Option<bool>,
	/// Makes every pause longer or shorter, after the rest of the change.
	#[field( omit )]
	pub waits: Option<Stretch>,
}

/// One line for the question that is open, with its words filled in.
#[schema( name = "ScriptPrompt" )]
pub struct Prompt {
	pub text: String,
	pub prompts_yes: bool,
	/// How long to wait after it, in milliseconds.
	pub wait_ms: u32,
}

/// The script for the question that is open, for the page that asks it.
#[schema( name = "ScriptPrompts" )]
pub struct Prompts {
	pub lines: Vec<Prompt>,
	pub repeats: u32,
	/// For a live call: what to say once repeated words that were no answer are over.
	pub heard: String,
	/// Whether heard has "say yes" in it.
	pub heard_prompts_yes: bool,
	/// After this long the helper sees a note.
	pub note_ms: u32,
	/// How long a sound may hold back the next line.
	pub hold_ms: u32,
	pub backup: bool,
}

impl Script {
	/// The game's own, for an account that has changed nothing.
	pub fn usual( language: &Language ) -> Script {
		let text = |n: usize , kind: &str| language.get( &format!( "voice.script.line_{n}.{kind}" ) ).to_string();
		Script {
			lines: USUAL_WAITS.iter().zip( 1.. ).map( |( wait , n )| Line { roll: text( n , "roll" ) , stall: text( n , "stall" ) , wait_seconds: *wait } ).collect(),
			repeats: USUAL_REPEATS,
			yes_words: String::new(),
			heard_words: language.get( "voice.script.heard" ).to_string(),
			backup: true,
		}
	}

	/// The script with a change to it, or why the change cannot be.
	pub fn with( mut self , change: Change , language: &Language ) -> Result<Script , Refusal> {
		if let Some( lines ) = change.lines {
			self.lines = clean( lines , language.get( "voice.say_yes" ) )?;
		}
		self.repeats = change.repeats.unwrap_or( self.repeats );
		if let Some( words ) = change.yes_words {
			self.yes_words = clean_text( "yes_words" , &words )?;
		}
		if let Some( words ) = change.heard_words {
			let words = clean_text( "heard_words" , &words )?;
			self.heard_words = if words.is_empty() { language.get( "voice.script.heard" ).to_string() } else { words };
		}
		self.backup = change.backup.unwrap_or( self.backup );
		if let Some( stretch ) = change.waits {
			for line in &mut self.lines {
				let wait = match stretch {
					Stretch::More => ( line.wait_seconds * 5 ).div_ceil( 4 ),
					Stretch::Less => line.wait_seconds * 4 / 5,
				};
				line.wait_seconds = wait.clamp( *WAITS.start() , *WAITS.end() );
			}
		}
		Ok( self )
	}

	/// The least time from the first line until the game may play on.
	pub fn length( &self ) -> Duration {
		let once: u32 = self.lines.iter().map( |line| line.wait_seconds ).sum();
		Duration::from_secs( u64::from( once ) * u64::from( self.repeats + 1 ) )
	}
}

fn clean_text( field: &'static str , text: &str ) -> Result<String , Refusal> {
	let text = text.split_whitespace().collect::<Vec<_>>().join( " " );
	if text.chars().count() > WORDS {
		return Err( invalid_field( field , format!( "{field}: a text must be at most {WORDS} characters" ) ) );
	}
	if text.replace( "{name}" , "" ).contains( [ '{' , '}' ] ) {
		return Err( invalid_field( field , format!( "{field}: a text may have only {{name}} in braces" ) ) );
	}
	Ok( text )
}

fn clean( mut lines: Vec<Line> , say_yes: &str ) -> Result<Vec<Line> , Refusal> {
	let bad = |why: &str| Err( invalid_field( "lines" , why ) );
	if lines.is_empty() || lines.len() > LINES {
		return bad( "lines must be 1 to 8" );
	}
	for line in &mut lines {
		if !WAITS.contains( &line.wait_seconds ) {
			return bad( "wait_seconds must be 1 to 300" );
		}
		line.roll = clean_text( "lines" , &line.roll )?;
		line.stall = clean_text( "lines" , &line.stall )?;
		// A stall is a real choice: nothing may lean toward an answer.
		if line.stall.to_lowercase().contains( say_yes ) {
			return bad( "a stall is a real choice, so its words may not have \"say yes\" in them" );
		}
		if line.stall.contains( '?' ) {
			return bad( "the game asks about the stall itself, so its words may have no question in them" );
		}
	}
	Ok( lines )
}

/// What to do next in a silence.
pub enum Due<'a> {
	Say( &'a Prompt ),
	/// It has taken long: the helper is told once.
	Note,
	/// The script is over: the default move.
	PlayOn,
}

impl Prompts {
	/// What to do next for a question that is open, and when. `next` in
	/// static/js/voice.js does the same on the page.
	pub fn due( &self , open: &Open ) -> ( Instant , Due<'_> ) {
		let count = self.lines.len();
		let at = open.latest + Duration::from_millis( self.lines[ open.done % count ].wait_ms.into() );
		let note_at = open.first + Duration::from_millis( self.note_ms.into() );
		if !open.is_long && note_at < at {
			return ( note_at , Due::Note );
		}
		let next = open.done + 1;
		( at , if next < count * ( self.repeats as usize + 1 ) { Due::Say( &self.lines[ next % count ] ) } else { Due::PlayOn } )
	}
}

#[cfg( test )]
mod tests {
	use super::*;

	fn language() -> Language {
		Language::embedded().unwrap()
	}

	fn line( roll: &str , stall: &str , wait_seconds: u32 ) -> Line {
		Line { roll: roll.into() , stall: stall.into() , wait_seconds }
	}

	fn with( lines: Vec<Line> ) -> Result<Script , Refusal> {
		Script::usual( &language() ).with( Change { lines: Some( lines ) , ..Change::default() } , &language() )
	}

	#[test]
	fn the_usual_script_keeps_its_own_rules() {
		let usual = Script::usual( &language() );
		assert!( usual.lines.iter().all( |line| !line.roll.is_empty() ) && !usual.heard_words.is_empty() );
		assert_eq!( with( usual.lines.clone() ).unwrap() , usual );
	}

	#[test]
	fn a_script_has_lines_and_limits() {
		assert!( with( vec![] ).is_err() && with( vec![ line( "Roll?" , "" , 5 ); 9 ] ).is_err() );
		assert!( with( vec![ line( "Roll?" , "" , 0 ) ] ).is_err() && with( vec![ line( "Roll?" , "" , 1 ) ] ).is_ok() && with( vec![ line( "Roll?" , "" , 301 ) ] ).is_err() );
		assert!( with( vec![ line( "Hi {who}!" , "" , 5 ) ] ).is_err() && with( vec![ line( &"a".repeat( 301 ) , "" , 5 ) ] ).is_err() );
		assert_eq!( with( vec![ line( "  Hi   {name}! " , "" , 5 ) ] ).unwrap().lines[ 0 ].roll , "Hi {name}!" );
	}

	#[test]
	fn the_words_before_a_stall_never_lean() {
		assert!( with( vec![ line( "Say yes!" , "Look, {name}!" , 5 ) ] ).is_ok() );
		assert!( with( vec![ line( "Roll?" , "Just SAY YES!" , 5 ) ] ).is_err() );
		assert!( with( vec![ line( "Roll?" , "You want it, right?" , 5 ) ] ).is_err() );
	}

	#[test]
	fn all_pauses_stretch_together_and_stay_in_their_limits() {
		let change = |waits| Change { waits: Some( waits ) , ..Change::default() };
		let script = with( vec![ line( "a?" , "" , 3 ) , line( "b?" , "" , 20 ) , line( "c?" , "" , 300 ) ] ).unwrap();
		let waits = |script: &Script| script.lines.iter().map( |line| line.wait_seconds ).collect::<Vec<_>>();
		assert_eq!( waits( &script.clone().with( change( Stretch::More ) , &language() ).unwrap() ) , [ 4 , 25 , 300 ] );
		assert_eq!( waits( &script.with( change( Stretch::Less ) , &language() ).unwrap() ) , [ 2 , 16 , 240 ] );
	}

	/// Plays a silence through, with lines that take no time: the second and
	/// what came at each point.
	fn play( repeats: u32 , waits: &[ u32 ] ) -> Vec<( u64 , String )> {
		let lines = waits.iter().zip( [ "a" , "b" , "c" ] ).map( |( wait , text )| Prompt { text: text.into() , prompts_yes: false , wait_ms: wait * 1_000 } ).collect();
		let prompts = Prompts { lines , repeats , heard: String::new() , heard_prompts_yes: false , note_ms: NOTE_MINUTES * 60_000 , hold_ms: HOLD_MS , backup: true };
		let start = Instant::now();
		let mut open = Open { first: start , latest: start , done: 0 , is_long: false };
		let mut out = Vec::new();
		loop {
			let ( at , due ) = prompts.due( &open );
			let text = match due {
				Due::Say( prompt ) => prompt.text.as_str(),
				Due::Note => "note",
				Due::PlayOn => "play on",
			};
			out.push( ( at.duration_since( start ).as_secs() , text.to_string() ) );
			match due {
				Due::PlayOn => return out,
				Due::Note => open.is_long = true,
				Due::Say( _ ) => ( open.done , open.latest ) = ( open.done + 1 , at ),
			}
		}
	}

	fn said( out: &[ ( u64 , String ) ] ) -> Vec<( u64 , &str )> {
		out.iter().map( |( at , text )| ( *at , text.as_str() ) ).collect()
	}

	#[test]
	fn the_list_comes_again_and_then_the_game_plays_on() {
		assert_eq!( said( &play( 0 , &[ 6 , 5 , 10 ] ) ) , [ ( 6 , "b" ) , ( 11 , "c" ) , ( 21 , "play on" ) ] );
		assert_eq!( said( &play( 1 , &[ 6 , 5 , 10 ] ) ) , [ ( 6 , "b" ) , ( 11 , "c" ) , ( 21 , "a" ) , ( 27 , "b" ) , ( 32 , "c" ) , ( 42 , "play on" ) ] );
		assert_eq!( said( &play( 0 , &[ 8 ] ) ) , [ ( 8 , "play on" ) ] );
	}

	#[test]
	fn the_helper_is_told_once_when_it_takes_long() {
		let out = play( 3 , &[ 100 , 100 ] );
		assert_eq!( out.iter().filter( |( _ , text )| text == "note" ).count() , 1 );
		assert!( out.windows( 2 ).all( |two| two[ 0 ].0 <= two[ 1 ].0 ) );
		assert_eq!( out.last().unwrap().0 , 800 , "the note takes no time from the script" );
	}

	#[test]
	fn the_length_is_every_pause_of_every_round() {
		let script = with( vec![ line( "a?" , "" , 6 ) , line( "b?" , "" , 14 ) ] ).unwrap();
		assert_eq!( Script { repeats: 2 , ..script }.length() , Duration::from_secs( 60 ) );
	}
}
