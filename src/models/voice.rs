//! Yes or no play: what an account has chosen for it, and the answers of each
//! day.
//!
//! The questions themselves belong to a table (`games/asking.rs`). What is said
//! and how long it waits is the script (`voice/script.rs`); its words are filled
//! in in `voice/words.rs`, and the tone is in `voice/style.rs`.

pub mod script;
pub mod style;
pub mod words;

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::agent::Own;
use crate::db::{ Tx , VOICE_DAYS , VOICE_SETTINGS };
use crate::errors::Result;
use crate::time::Time;
use crate::language::Language;
use script::Script;
use style::{ Change , ForGame , Style };

/// How many of the latest answers an agent is shown.
const RECENT: usize = 6;
/// How fast the voice speaks, as a browser counts it. The middle one is normal.
const SPEECH_RATES: [ f64; 5 ] = [ 0.6 , 0.75 , 0.9 , 1.05 , 1.25 ];
const SPEECH_NORMAL: usize = 2;
/// The words heard that the day's summary shows, the newest ones.
const HEARD: usize = 20;
/// The answers one day keeps, the newest ones.
const DAY_KEEPS: usize = 2_000;
/// The same for what was done in silences.
const QUIET_KEEPS: usize = 100;

/// A small change to one setting.
#[schema( name = "VoiceStep" )]
pub enum Step {
	More,
	Less,
	Normal,
}

/// Who talks with the player.
#[schema( name = "VoiceTalker" )]
pub enum Talker {
	/// An agent over MCP, on a call or in a voice chat. An open game page stands in when it goes quiet.
	Agent,
	/// The live call that is started at the table.
	Call,
	/// The voice of the device, on each device where it is turned on.
	Device,
	/// Nobody: only the Yes and No buttons.
	Nobody,
}

/// What keeps the voice and the board together.
#[schema( name = "VoiceSync" )]
pub enum Sync {
	/// The next step waits until the voice has said the last one, for a limited time.
	BoardWaits,
	/// The board goes on at its own speed, and the voice leaves out what is old.
	VoiceKeepsUp,
}

/// Who gave an answer.
#[schema( name = "VoiceAnswerer" )]
pub enum Answerer {
	/// The player, by voice or by a tap.
	Player,
	/// An assistant who reports the player's own answer.
	Assistant,
	/// The game, after silence.
	Game,
}

/// How the game got an answer.
#[schema( name = "VoiceHow" )]
pub enum How {
	/// A tap, or a key.
	Tap,
	/// A clear word in a live call.
	Words,
	/// Found in repeated words, in a live call.
	Hidden,
}

#[schema( name = "VoiceAnswer" )]
pub enum Answer {
	Yes,
	No,
	/// Nothing was said.
	Silence,
	LateYes,
	LateNo,
}

/// What an account has chosen.
#[derive( Debug , Clone , Serialize , Deserialize )]
#[serde( default )]
pub struct Settings {
	/// Whether the page asks yes or no questions.
	pub on: bool,
	/// Whether it asks before each roll, or rolls by itself.
	pub ask_roll: bool,
	pub talker: Talker,
	pub sync: Sync,
	/// A place in `SPEECH_RATES`.
	speech: usize,
	/// The page's distance from UTC, so a day starts at the player's midnight.
	utc_offset_min: Option<i64>,
	/// How the game speaks: what is kept, and what holds at one table only.
	style: Change,
	game_style: Option<ForGame>,
	/// What is said and how long it waits, or `None` for the game's own.
	pub script: Option<Script>,
}

impl Default for Settings {
	fn default() -> Settings {
		Settings {
			on: false,
			ask_roll: true,
			talker: Talker::Agent,
			sync: Sync::BoardWaits,
			speech: SPEECH_NORMAL,
			utc_offset_min: None,
			style: Change::default(),
			game_style: None,
			script: None,
		}
	}
}

/// One question and what came of it.
#[derive( Debug , Clone , Serialize , Deserialize )]
pub struct Entry {
	pub at: Time,
	pub game: String,
	/// roll, buy or place.
	pub kind: String,
	pub answer: Answer,
	pub by: Answerer,
	/// From the end of the question to the answer, when it is known.
	pub ms: Option<u32>,
	/// The words an agent heard, as it sent them.
	#[serde( default )]
	pub heard: String,
	/// The question before it had "say yes" in it.
	#[serde( default )]
	pub prompted: bool,
	/// How it came, when the page said so.
	#[serde( default )]
	pub how: Option<How>,
}

/// Something the game did, or could not do, while nobody answered.
#[schema( name = "SilenceEvent" )]
pub enum QuietEvent {
	/// Said the next line of the script.
	Asked,
	/// A sound held back the next line, for seconds.
	Held,
	/// The agent did not come back, and the game's page asked by itself.
	AgentGone,
	/// It has taken long, and the helper saw a note.
	Long,
	/// The script was over, and the game made the default move.
	PlayedOn,
}

/// One thing that happened in a silence.
#[schema( name = "SilenceEntry" )]
pub struct Quiet {
	pub at: Time,
	/// The table.
	pub game: String,
	/// roll, buy or place.
	pub kind: String,
	pub event: QuietEvent,
	/// How long the silence before it was, or how long the sound held, in seconds.
	pub seconds: u32,
}

#[derive( Debug , Clone , Default , Serialize , Deserialize )]
pub struct Day {
	pub date: String,
	pub entries: Vec<Entry>,
	/// What the game did in the silences, the newest last.
	#[serde( default )]
	pub quiet: Vec<Quiet>,
}

/// How fast the game talks.
#[schema( name = "VoicePace" )]
pub struct Pace {
	/// How fast the voice speaks; 0.9 is normal.
	pub speech_rate: f64,
}

/// One day in numbers.
#[schema( name = "VoiceDay" )]
pub struct Summary {
	/// The day, as YYYY-MM-DD.
	pub date: String,
	pub questions: usize,
	pub yes: usize,
	pub no: usize,
	/// Choices nothing was said about, so the game made the default move.
	pub silences: usize,
	/// Answers that came after the game had moved on. They are not in yes or no.
	pub late: usize,
	/// Of the answers, how many an assistant reported.
	pub by_assistant: usize,
	/// Of the yes answers, how many came after a question with "say yes" in it. They show that the
	/// player tried, and not always that they chose.
	pub prompted: usize,
	/// The usual time to answer, in milliseconds, or null when none was measured.
	pub usual_answer_ms: Option<u32>,
	/// The longest time to answer, in milliseconds.
	pub longest_answer_ms: Option<u32>,
}

/// An answer with the words that were heard.
#[schema( name = "VoiceHeard" )]
pub struct Heard {
	pub at: Time,
	/// roll, buy or place.
	pub kind: String,
	pub answer: Answer,
	/// What the agent heard, or empty when it did not say.
	pub heard: String,
	/// Whether the question before it had "say yes" in it.
	pub prompted: bool,
	/// How the answer came, or null when it is not known.
	pub how: Option<How>,
}

impl Answer {
	fn is_late( self ) -> bool {
		matches!( self , Answer::LateYes | Answer::LateNo )
	}
}

impl Settings {
	/// Today, where the player is.
	pub fn today( &self ) -> String {
		self.date_of( Time::now() )
	}

	fn date_of( &self , at: Time ) -> String {
		at.plus_minutes( self.utc_offset_min.unwrap_or( 0 ) ).date()
	}

	pub fn set_utc_offset( &mut self , minutes: i64 ) {
		self.utc_offset_min = Some( minutes.clamp( -14 * 60 , 14 * 60 ) );
	}

	/// Whether the page's distance from UTC is not the one kept.
	pub fn is_elsewhere( &self , minutes: i64 ) -> bool {
		self.utc_offset_min != Some( minutes )
	}

	/// What is said and how long it waits.
	pub fn script( &self , language: &Language ) -> Script {
		self.script.clone().unwrap_or_else( || Script::usual( language ) )
	}

	/// How the game speaks at a table.
	pub fn style_at( &self , game_id: &str ) -> Style {
		self.style_for( None , Some( game_id ) )
	}

	/// How it speaks where nothing else was asked for.
	pub fn style_kept( &self ) -> Style {
		self.style.clone().decided()
	}

	/// How one agent speaks: its own settings over the ones for everyone.
	pub fn style_for( &self , own: Option<&Own> , game_id: Option<&str> ) -> Style {
		let mut change = self.style.clone();
		if let Some( here ) = game_id.and_then( |id| self.change_at( id ) ) {
			change.take( here.clone() );
		}
		if let Some( own ) = own {
			change.take( own.style.clone() );
			if let Some( here ) = own.game_style.as_ref().filter( |here| Some( here.game_id.as_str() ) == game_id ) {
				change.take( here.change.clone() );
			}
		}
		change.decided()
	}

	/// What holds at this table only.
	pub fn change_at( &self , game_id: &str ) -> Option<&Change> {
		self.game_style.as_ref().filter( |here| here.game_id == game_id ).map( |here| &here.change )
	}

	/// The table with a change of its own.
	pub fn game_with_change( &self ) -> Option<&str> {
		self.game_style.as_ref().map( |here| here.game_id.as_str() )
	}

	/// Changes how it speaks: from now on, or at one table only.
	pub fn set_style( &mut self , change: Change , only_at: Option<&str> ) {
		style::set( &mut self.style , &mut self.game_style , change , only_at );
	}

	/// Settles the change of one table: it holds from now on, or is gone.
	pub fn settle_style( &mut self , keep: bool ) {
		style::settle( &mut self.style , &mut self.game_style , keep );
	}

	/// How fast the voice speaks, as a browser counts it.
	pub fn speech_rate( &self ) -> f64 {
		SPEECH_RATES[ self.speech.min( SPEECH_RATES.len() - 1 ) ]
	}

	/// The same for a voice that is told in words. The middle one says nothing.
	pub fn speech_words( &self ) -> &'static str {
		match self.speech {
			0 => "Speak very slowly, with a clear pause after each sentence.",
			1 => "Speak slowly.",
			SPEECH_NORMAL => "",
			3 => "Speak a little faster than usual.",
			_ => "Speak fast, but clearly.",
		}
	}

	pub fn step_speech( &mut self , step: Step ) {
		self.speech = match step {
			Step::More => ( self.speech + 1 ).min( SPEECH_RATES.len() - 1 ),
			Step::Less => self.speech.saturating_sub( 1 ),
			Step::Normal => SPEECH_NORMAL,
		};
	}

	pub fn pace( &self ) -> Pace {
		Pace { speech_rate: self.speech_rate() }
	}
}

impl Day {
	/// How long the answers took, shortest first.
	fn times( entries: &[ Entry ] ) -> Vec<u32> {
		let mut times: Vec<u32> = entries.iter().filter( |entry| !entry.answer.is_late() ).filter_map( |entry| entry.ms ).collect();
		times.sort_unstable();
		times
	}

	/// The latest answers and silences, the newest last.
	pub fn recent( &self ) -> Vec<Answer> {
		self.entries[ self.entries.len().saturating_sub( RECENT ) .. ].iter().map( |entry| entry.answer ).collect()
	}

	/// The latest answers that say what was heard, the newest last.
	pub fn heard( &self ) -> Vec<Heard> {
		let mut rows: Vec<Heard> = self
			.entries
			.iter()
			.rev()
			.filter( |entry| !entry.heard.is_empty() || entry.prompted )
			.take( HEARD )
			.map( |entry| Heard { at: entry.at , kind: entry.kind.clone() , answer: entry.answer , heard: entry.heard.clone() , prompted: entry.prompted , how: entry.how } )
			.collect();
		rows.reverse();
		rows
	}

	pub fn summary( &self ) -> Summary {
		let count = |of: &dyn Fn( &Entry ) -> bool| self.entries.iter().filter( |entry| of( entry ) ).count();
		let times = Day::times( &self.entries );
		let late = count( &|entry| entry.answer.is_late() );
		Summary {
			date: self.date.clone(),
			questions: self.entries.len() - late,
			yes: count( &|entry| entry.answer == Answer::Yes ),
			no: count( &|entry| entry.answer == Answer::No ),
			silences: count( &|entry| entry.answer == Answer::Silence ),
			late,
			by_assistant: count( &|entry| entry.by == Answerer::Assistant ),
			prompted: count( &|entry| entry.prompted && entry.answer == Answer::Yes ),
			usual_answer_ms: ( !times.is_empty() ).then( || times[ ( times.len() - 1 ) / 2 ] ),
			longest_answer_ms: times.last().copied(),
		}
	}
}

pub fn settings( tx: &Tx , user_id: u64 ) -> Result<Settings> {
	Ok( tx.get( VOICE_SETTINGS , user_id )?.unwrap_or_default() )
}

pub fn change_settings( tx: &Tx , user_id: u64 , work: impl FnOnce( &mut Settings ) ) -> Result<Settings> {
	let mut settings = settings( tx , user_id )?;
	work( &mut settings );
	tx.put( VOICE_SETTINGS , user_id , &settings )?;
	super::mirrors::settings_changed( tx , user_id )?;
	Ok( settings )
}

/// Another account takes these settings. Its clock is its own.
pub fn copy_settings( tx: &Tx , from: u64 , to: u64 ) -> Result<()> {
	let utc_offset_min = settings( tx , to )?.utc_offset_min;
	tx.put( VOICE_SETTINGS , to , &Settings { utc_offset_min , ..settings( tx , from )? } )
}

fn day_key( user_id: u64 , date: &str ) -> Vec<u8> {
	[ user_id.to_be_bytes().as_slice() , date.as_bytes() ].concat()
}

/// Today's answers. Yesterday's do not count: every day starts new.
pub fn today( tx: &Tx , user_id: u64 , settings: &Settings ) -> Result<Day> {
	let date = settings.today();
	Ok( tx.get( VOICE_DAYS , day_key( user_id , &date ) )?.unwrap_or( Day { date , ..Day::default() } ) )
}

pub fn record( tx: &Tx , user_id: u64 , entry: Entry ) -> Result<()> {
	let mut day = today( tx , user_id , &settings( tx , user_id )? )?;
	day.entries.push( entry );
	if day.entries.len() > DAY_KEEPS {
		day.entries.remove( 0 );
	}
	tx.put( VOICE_DAYS , day_key( user_id , &day.date ) , &day )
}

/// Keeps what the game did in a silence, for the helpers.
pub fn record_quiet( tx: &Tx , user_id: u64 , quiet: Quiet ) -> Result<()> {
	let mut day = today( tx , user_id , &settings( tx , user_id )? )?;
	day.quiet.push( quiet );
	if day.quiet.len() > QUIET_KEEPS {
		day.quiet.remove( 0 );
	}
	tx.put( VOICE_DAYS , day_key( user_id , &day.date ) , &day )
}

#[cfg( test )]
mod tests {
	use super::*;

	#[test]
	fn an_answer_from_before_calls_still_loads() {
		let old = r#"{"at":"2026-12-01T10:00:00Z","game":"g","kind":"roll","wording":1,"answer":"yes","by":"player","ms":900}"#;
		assert_eq!( serde_json::from_str::<Entry>( old ).unwrap().how , None );
	}

	fn entry( answer: Answer , ms: Option<u32> ) -> Entry {
		Entry { at: Time::now() , game: "g".into() , kind: "roll".into() , answer , by: Answerer::Player , ms , heard: String::new() , prompted: false , how: None }
	}

	fn day( entries: Vec<Entry> ) -> Day {
		Day { date: "2026-12-26".into() , entries , ..Day::default() }
	}

	#[test]
	fn a_change_for_one_table_is_kept_or_dropped() {
		let name = |name: &str| Change { nicknames: Some( vec![ name.into() ] ) , ..Change::default() };
		let mut settings = Settings::default();
		settings.set_style( name( "Bee" ) , None );
		settings.set_style( name( "Queen Bee" ) , Some( "g" ) );
		assert_eq!( ( settings.style_at( "g" ).nicknames.join( "," ) , settings.style_at( "h" ).nicknames.join( "," ) ) , ( "Queen Bee".into() , "Bee".into() ) );
		let mut dropped = settings.clone();
		dropped.settle_style( false );
		assert_eq!( dropped.style_at( "g" ).nicknames.join( "," ) , "Bee" );
		settings.settle_style( true );
		assert_eq!( settings.style_at( "h" ).nicknames.join( "," ) , "Queen Bee" );
		// A change from now on is also heard at the table with one of its own.
		settings.set_style( name( "Bumble" ) , Some( "g" ) );
		settings.set_style( name( "Bee" ) , None );
		assert_eq!( settings.style_at( "g" ).nicknames.join( "," ) , "Bee" );
	}

	#[test]
	fn the_day_keeps_what_was_heard() {
		let mut entries = vec![ entry( Answer::Yes , None ) , entry( Answer::Yes , None ) , entry( Answer::No , None ) ];
		entries[ 1 ].heard = "yes yes yeah".into();
		entries[ 1 ].prompted = true;
		let today = day( entries );
		assert_eq!( today.summary().prompted , 1 );
		let heard = today.heard();
		assert_eq!( ( heard.len() , heard[ 0 ].heard.as_str() , heard[ 0 ].prompted ) , ( 1 , "yes yes yeah" , true ) );
	}

	#[test]
	fn a_day_starts_at_the_players_midnight() {
		let mut settings = Settings::default();
		let at = Time::parse( "2026-12-27T03:00:00Z" ).unwrap();
		assert_eq!( settings.date_of( at ) , "2026-12-27" );
		settings.set_utc_offset( -300 );
		assert_eq!( settings.date_of( at ) , "2026-12-26" );
	}

	#[test]
	fn a_summary_counts_late_answers_apart() {
		let mut entries = vec![ entry( Answer::Yes , Some( 1_000 ) ) , entry( Answer::No , Some( 3_000 ) ) , entry( Answer::Silence , None ) ];
		entries.push( entry( Answer::LateNo , None ) );
		let summary = day( entries ).summary();
		assert_eq!( ( summary.questions , summary.yes , summary.no , summary.silences , summary.late ) , ( 3 , 1 , 1 , 1 , 1 ) );
		assert_eq!( ( summary.usual_answer_ms , summary.longest_answer_ms ) , ( Some( 1_000 ) , Some( 3_000 ) ) );
	}
}
