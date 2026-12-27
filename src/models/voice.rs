//! Yes or no play: what an account has chosen for it, the answers of each
//! day, and the pace that follows from both.
//!
//! The questions themselves belong to a table (`games/asking.rs`); their words
//! are in `voice/words.rs`.

pub mod words;

use macros::schema;
use serde::{ Deserialize , Serialize };

use crate::db::{ Tx , VOICE_DAYS , VOICE_SETTINGS };
use crate::errors::Result;
use crate::time::Time;

pub const WAIT_MIN_MS: u32 = 4_000;
pub const WAIT_MAX_MS: u32 = 10_000;
pub const WAIT_START_MS: u32 = 6_000;
/// Added to how long the player takes, so an answer is not cut off.
const WAIT_EXTRA_MS: u32 = 2_000;
const WAIT_STEP_MS: u32 = 1_500;
/// The wait of the modes that give more time, and the least they add.
const WAIT_LONG_MS: u32 = 12_000;
const WAIT_LONGEST_MS: u32 = 15_000;
const WAIT_LONG_EXTRA_MS: u32 = 5_000;
/// The wait follows this many of the latest questions, so that a hard stretch
/// does not set it for the rest of the day.
const WAIT_LOOKS_BACK: usize = 10;
/// How many of the latest answers an agent is shown.
const RECENT: usize = 6;
/// A mode ends by itself after this long, unless it is set again.
const MODE_MINUTES: i64 = 15;
/// Silences in a row before each choice is asked about only once.
const QUIET_AFTER: usize = 4;
/// In quiet play, every so many choices are asked about twice again.
const QUIET_FULL_EVERY: usize = 4;
/// How fast the voice speaks, as a browser counts it. The middle one is normal.
const SPEECH_RATES: [ f64; 5 ] = [ 0.6 , 0.75 , 0.9 , 1.05 , 1.25 ];
const SPEECH_NORMAL: usize = 2;
/// The answers one day keeps, the newest ones.
const DAY_KEEPS: usize = 2_000;

/// A small change to one setting.
#[schema( name = "VoiceStep" )]
pub enum Step {
	More,
	Less,
	Normal,
}

/// How the game asks right now. It changes at once, in either direction, and goes back to usual by
/// itself after 15 minutes.
#[schema( name = "VoiceMode" )]
pub enum Mode {
	/// As the pace settings say.
	Usual,
	/// Much longer to answer, and two asks.
	MoreTime,
	/// Each choice is asked about once.
	OneAsk,
	/// The least to answer: the game rolls by itself, and asks about stalls once with much longer to
	/// answer.
	Easy,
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
	/// A place in `SPEECH_RATES`.
	speech: usize,
	/// An assistant's own wait and number of asks, for the day they were set.
	wait_ms: Option<u32>,
	asks: Option<u32>,
	set_on: String,
	mode: Option<Mode>,
	mode_until: Option<Time>,
	/// The page's distance from UTC, so a day starts at the player's midnight.
	utc_offset_min: Option<i64>,
}

impl Default for Settings {
	fn default() -> Settings {
		Settings {
			on: false,
			ask_roll: true,
			speech: SPEECH_NORMAL,
			wait_ms: None,
			asks: None,
			set_on: String::new(),
			mode: None,
			mode_until: None,
			utc_offset_min: None,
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
	/// Which of the wordings was used, from 1.
	pub wording: usize,
	pub answer: Answer,
	pub by: Answerer,
	/// From the end of the question to the answer, when it is known.
	pub ms: Option<u32>,
}

#[derive( Debug , Clone , Default , Serialize , Deserialize )]
pub struct Day {
	pub date: String,
	pub entries: Vec<Entry>,
}

/// How the next question is asked.
#[schema( name = "VoicePace" )]
pub struct Pace {
	/// How long to wait for an answer after a question, in milliseconds.
	pub wait_ms: u32,
	/// How many times one choice is asked about before the game makes the default move: 1 or 2.
	pub asks: u32,
	/// How fast the voice speaks; 0.9 is normal.
	pub speech_rate: f64,
	/// How the game asks right now. wait_ms and asks already follow it.
	pub mode: Mode,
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
	/// The usual time to answer, in milliseconds, or null when none was measured.
	pub usual_answer_ms: Option<u32>,
	/// The longest time to answer, in milliseconds.
	pub longest_answer_ms: Option<u32>,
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

	pub fn set_mode( &mut self , mode: Mode ) {
		self.mode_until = Some( Time::now().plus_minutes( MODE_MINUTES ) );
		self.mode = Some( mode );
	}

	pub fn mode_now( &self ) -> Mode {
		let is_on = self.mode_until.is_some_and( |until| !until.is_past() );
		self.mode.filter( |_| is_on ).unwrap_or( Mode::Usual )
	}

	/// Whether rolling is asked about right now.
	pub fn asks_roll( &self ) -> bool {
		self.ask_roll && self.mode_now() != Mode::Easy
	}

	pub fn step_speech( &mut self , step: Step ) {
		self.speech = match step {
			Step::More => ( self.speech + 1 ).min( SPEECH_RATES.len() - 1 ),
			Step::Less => self.speech.saturating_sub( 1 ),
			Step::Normal => SPEECH_NORMAL,
		};
	}

	/// A person's change to the wait or the number of asks holds until the
	/// day ends; `day` is today's.
	pub fn step_day( &mut self , day: &Day , wait: Option<Step> , asks: Option<Step> ) {
		let now = self.usual_pace( day );
		if self.set_on != day.date {
			( self.wait_ms , self.asks ) = ( None , None );
			self.set_on.clone_from( &day.date );
		}
		if let Some( step ) = wait {
			self.wait_ms = match step {
				Step::More => Some( ( now.wait_ms + WAIT_STEP_MS ).min( WAIT_MAX_MS ) ),
				Step::Less => Some( now.wait_ms.saturating_sub( WAIT_STEP_MS ).max( WAIT_MIN_MS ) ),
				Step::Normal => None,
			};
		}
		if let Some( step ) = asks {
			self.asks = match step {
				Step::More => Some( 2 ),
				Step::Less => Some( 1 ),
				Step::Normal => None,
			};
		}
	}

	pub fn pace( &self , day: &Day ) -> Pace {
		let mut pace = self.usual_pace( day );
		pace.mode = self.mode_now();
		if matches!( pace.mode , Mode::MoreTime | Mode::Easy ) {
			pace.wait_ms = ( pace.wait_ms + WAIT_LONG_EXTRA_MS ).clamp( WAIT_LONG_MS , WAIT_LONGEST_MS );
		}
		match pace.mode {
			Mode::Usual => {}
			Mode::MoreTime => pace.asks = 2,
			Mode::OneAsk | Mode::Easy => pace.asks = 1,
		}
		pace
	}

	/// The pace without the mode.
	fn usual_pace( &self , day: &Day ) -> Pace {
		let set_today = self.set_on == day.date;
		Pace {
			wait_ms: self.wait_ms.filter( |_| set_today ).unwrap_or_else( || day.wait_ms() ),
			asks: self.asks.filter( |_| set_today ).unwrap_or_else( || day.asks() ),
			speech_rate: SPEECH_RATES[ self.speech.min( SPEECH_RATES.len() - 1 ) ],
			mode: Mode::Usual,
		}
	}
}

impl Day {
	/// How long the answers took, shortest first. A silence says nothing about
	/// how long to wait, so it never makes the wait shorter.
	fn times( entries: &[ Entry ] ) -> Vec<u32> {
		let mut times: Vec<u32> = entries.iter().filter( |entry| !entry.answer.is_late() ).filter_map( |entry| entry.ms ).collect();
		times.sort_unstable();
		times
	}

	/// The latest answers and silences, the newest last.
	pub fn recent( &self ) -> Vec<Answer> {
		self.latest( RECENT ).iter().map( |entry| entry.answer ).collect()
	}

	fn latest( &self , count: usize ) -> &[ Entry ] {
		&self.entries[ self.entries.len().saturating_sub( count ) .. ]
	}

	fn wait_ms( &self ) -> u32 {
		let latest = self.latest( WAIT_LOOKS_BACK );
		let times = Day::times( latest );
		// A few quick answers do not yet mean that she is always quick.
		let usual = match times.len() {
			0 => WAIT_START_MS,
			count => {
				let slow = times[ ( count - 1 ) * 4 / 5 ].saturating_add( WAIT_EXTRA_MS );
				if count < 3 { slow.max( WAIT_START_MS ) } else { slow }
			}
		};
		let late = latest.iter().filter( |entry| entry.answer.is_late() );
		let late = late.map( |entry| entry.ms.unwrap_or( WAIT_START_MS ).saturating_add( WAIT_EXTRA_MS ) ).max().unwrap_or( 0 );
		usual.max( late ).clamp( WAIT_MIN_MS , WAIT_MAX_MS )
	}

	fn asks( &self ) -> u32 {
		let silent = self.entries.iter().rev().take_while( |entry| entry.answer == Answer::Silence ).count();
		if silent < QUIET_AFTER || ( silent - QUIET_AFTER ) % QUIET_FULL_EVERY == QUIET_FULL_EVERY - 1 { 2 } else { 1 }
	}

	/// Which of `count` wordings of a kind of question is next, from 1: not
	/// the one used last, then the one answered most often.
	pub fn wording( &self , kind: &str , count: usize ) -> usize {
		let used = || self.entries.iter().filter( |entry| entry.kind == kind );
		let last = used().next_back().map_or( 0 , |entry| entry.wording );
		let score = |wording: usize| {
			let asked = used().filter( |entry| entry.wording == wording ).count();
			let answered = used().filter( |entry| entry.wording == wording && entry.answer != Answer::Silence ).count();
			// One untried wording counts as half answered, so each gets its turn.
			( ( 2 * answered + 1 ) * 1_000 / ( 2 * asked + 2 ) , std::cmp::Reverse( asked ) , std::cmp::Reverse( wording ) )
		};
		( 1..=count ).filter( |wording| count == 1 || *wording != last ).max_by_key( |wording| score( *wording ) ).unwrap_or( 1 )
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
			usual_answer_ms: ( !times.is_empty() ).then( || times[ ( times.len() - 1 ) / 2 ] ),
			longest_answer_ms: times.last().copied(),
		}
	}
}

pub fn settings( tx: &Tx , user_id: u64 ) -> Result<Settings> {
	Ok( tx.get( VOICE_SETTINGS , user_id )?.unwrap_or_default() )
}

pub fn change_settings( tx: &Tx , user_id: u64 , work: impl FnOnce( &mut Settings , &Day ) ) -> Result<Settings> {
	let mut settings = settings( tx , user_id )?;
	let day = today( tx , user_id , &settings )?;
	work( &mut settings , &day );
	tx.put( VOICE_SETTINGS , user_id , &settings )?;
	Ok( settings )
}

fn day_key( user_id: u64 , date: &str ) -> Vec<u8> {
	[ user_id.to_be_bytes().as_slice() , date.as_bytes() ].concat()
}

/// Today's answers. Yesterday's do not count: every day starts new.
pub fn today( tx: &Tx , user_id: u64 , settings: &Settings ) -> Result<Day> {
	let date = settings.today();
	Ok( tx.get( VOICE_DAYS , day_key( user_id , &date ) )?.unwrap_or( Day { date , entries: Vec::new() } ) )
}

pub fn record( tx: &Tx , user_id: u64 , entry: Entry ) -> Result<()> {
	let mut day = today( tx , user_id , &settings( tx , user_id )? )?;
	day.entries.push( entry );
	if day.entries.len() > DAY_KEEPS {
		day.entries.remove( 0 );
	}
	tx.put( VOICE_DAYS , day_key( user_id , &day.date ) , &day )
}

#[cfg( test )]
mod tests {
	use super::*;

	fn entry( answer: Answer , ms: Option<u32> ) -> Entry {
		Entry { at: Time::now() , game: "g".into() , kind: "roll".into() , wording: 1 , answer , by: Answerer::Player , ms }
	}

	fn day( entries: Vec<Entry> ) -> Day {
		Day { date: "2026-12-26".into() , entries }
	}

	fn silences( count: usize ) -> Day {
		day( ( 0..count ).map( |_| entry( Answer::Silence , None ) ).collect() )
	}

	#[test]
	fn a_hard_stretch_does_not_set_the_wait_for_the_day() {
		let settings = Settings::default();
		let mut entries = vec![ entry( Answer::LateYes , Some( 9_000 ) ) ];
		assert_eq!( settings.pace( &day( entries.clone() ) ).wait_ms , WAIT_MAX_MS );
		entries.extend( vec![ entry( Answer::Yes , Some( 1_000 ) ); WAIT_LOOKS_BACK ] );
		assert_eq!( settings.pace( &day( entries ) ).wait_ms , WAIT_MIN_MS );
	}

	#[test]
	fn a_mode_holds_at_once_and_lapses() {
		let today = day( vec![] );
		let mut settings = Settings::default();
		let with = |settings: &Settings| {
			let pace = settings.pace( &today );
			( pace.wait_ms , pace.asks , settings.asks_roll() )
		};
		let usual = with( &settings );
		assert_eq!( usual , ( WAIT_START_MS , 2 , true ) );
		settings.set_mode( Mode::MoreTime );
		assert_eq!( with( &settings ) , ( WAIT_LONG_MS , 2 , true ) );
		settings.set_mode( Mode::OneAsk );
		assert_eq!( with( &settings ) , ( WAIT_START_MS , 1 , true ) );
		settings.set_mode( Mode::Easy );
		assert_eq!( with( &settings ) , ( WAIT_LONG_MS , 1 , false ) );
		// A step of the pace starts from the usual one, not from the mode's.
		settings.step_day( &today , Some( Step::More ) , None );
		assert_eq!( settings.wait_ms , Some( WAIT_START_MS + WAIT_STEP_MS ) );
		settings.step_day( &today , Some( Step::Normal ) , None );
		settings.mode_until = Some( Time::now().plus_minutes( -1 ) );
		assert_eq!( with( &settings ) , usual );
	}

	#[test]
	fn the_wait_follows_the_answers_within_its_limits() {
		let settings = Settings::default();
		let wait = |entries| settings.pace( &day( entries ) ).wait_ms;
		assert_eq!( wait( vec![] ) , WAIT_START_MS );
		assert_eq!( wait( vec![ entry( Answer::Yes , Some( 500 ) ) ] ) , WAIT_START_MS );
		assert_eq!( wait( vec![ entry( Answer::Yes , Some( 500 ) ); 4 ] ) , WAIT_MIN_MS );
		assert_eq!( wait( vec![ entry( Answer::No , Some( 5_000 ) ); 4 ] ) , 7_000 );
		assert_eq!( wait( vec![ entry( Answer::Yes , Some( 60_000 ) ) ] ) , WAIT_MAX_MS );
	}

	#[test]
	fn silence_does_not_shorten_the_wait_and_a_late_answer_makes_it_longer() {
		let settings = Settings::default();
		assert_eq!( settings.pace( &silences( 20 ) ).wait_ms , WAIT_START_MS );
		let mut entries = vec![ entry( Answer::Yes , Some( 500 ) ); 4 ];
		entries.push( entry( Answer::LateYes , None ) );
		assert_eq!( settings.pace( &day( entries ) ).wait_ms , 8_000 );
	}

	#[test]
	fn quiet_play_asks_once_and_now_and_then_twice() {
		let asks: Vec<u32> = ( 0..13 ).map( |count| silences( count ).asks() ).collect();
		assert_eq!( asks , [ 2 , 2 , 2 , 2 , 1 , 1 , 1 , 2 , 1 , 1 , 1 , 2 , 1 ] );
		let mut answered = silences( 6 );
		answered.entries.push( entry( Answer::No , None ) );
		assert_eq!( answered.asks() , 2 );
	}

	#[test]
	fn a_persons_change_holds_until_the_day_ends() {
		let mut settings = Settings::default();
		let today = day( vec![] );
		settings.step_day( &today , Some( Step::More ) , Some( Step::Less ) );
		settings.step_speech( Step::Less );
		let pace = settings.pace( &today );
		assert_eq!( ( pace.wait_ms , pace.asks , pace.speech_rate ) , ( 7_500 , 1 , 0.75 ) );
		for _ in 0..5 {
			settings.step_day( &today , Some( Step::More ) , None );
		}
		assert_eq!( settings.pace( &today ).wait_ms , WAIT_MAX_MS );
		let tomorrow = Day { date: "2026-12-27".into() , entries: vec![] };
		assert_eq!( ( settings.pace( &tomorrow ).wait_ms , settings.pace( &tomorrow ).asks ) , ( WAIT_START_MS , 2 ) );
		settings.step_day( &today , Some( Step::Normal ) , Some( Step::Normal ) );
		assert_eq!( ( settings.pace( &today ).wait_ms , settings.pace( &today ).asks ) , ( WAIT_START_MS , 2 ) );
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
	fn wordings_do_not_repeat_and_the_answered_one_comes_back() {
		let mut today = day( vec![] );
		let first = today.wording( "roll" , 3 );
		today.entries.push( Entry { wording: first , ..entry( Answer::Yes , None ) } );
		let second = today.wording( "roll" , 3 );
		assert_ne!( first , second );
		today.entries.push( Entry { wording: second , ..entry( Answer::Silence , None ) } );
		assert_eq!( today.wording( "roll" , 3 ) , first );
		assert_eq!( today.wording( "buy" , 1 ) , 1 );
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
