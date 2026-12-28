//! Which open page speaks the questions of a player at a table. Only one
//! does, and an agent that asks for the questions is told so, so that nobody
//! hears a question twice. Kept in memory: a page says it again every few
//! seconds.

use std::collections::HashMap;
use std::sync::{ Mutex , MutexGuard };
use std::time::{ Duration , Instant };

use macros::schema;

/// A page that has said nothing for this long is not speaking any more.
const HOLDS: Duration = Duration::from_secs( 20 );

/// The instance, the table and the player.
pub type Place = ( String , String , u64 );

struct Speaker {
	page: String,
	/// It speaks only because the agent has gone quiet.
	is_backup: bool,
	until: Instant,
	/// The question it finished asking last, and when.
	asked: Option<( u64 , String , Instant )>,
}

#[derive( Default )]
pub struct Speakers( Mutex<HashMap<Place , Speaker>> );

impl Speakers {
	fn all( &self ) -> MutexGuard<'_ , HashMap<Place , Speaker>> {
		self.0.lock().unwrap_or_else( |poisoned| poisoned.into_inner() )
	}

	/// Makes `page` the one that speaks, unless another one does. `asked` is a
	/// question it has just finished asking.
	pub fn claim( &self , place: Place , page: &str , asked: Option<( u64 , String )> , is_backup: bool ) -> bool {
		let now = Instant::now();
		let mut all = self.all();
		all.retain( |_ , speaker| speaker.until > now );
		if all.get( &place ).is_some_and( |speaker| speaker.page != page ) {
			return false;
		}
		let speaker = all.entry( place ).or_insert_with( || Speaker { page: page.to_string() , is_backup , until: now , asked: None } );
		speaker.until = now + HOLDS;
		speaker.is_backup = is_backup;
		if let Some( ( version , question ) ) = asked {
			speaker.asked = Some( ( version , question , now ) );
		}
		true
	}

	pub fn release( &self , place: &Place , page: &str ) {
		let mut all = self.all();
		if all.get( place ).is_some_and( |speaker| speaker.page == page ) {
			all.remove( place );
		}
	}

	/// Whether this page is the one that speaks, in place of an agent. One that
	/// spoke for itself before is not.
	pub fn is_backup( &self , place: &Place , page: &str ) -> bool {
		self.all().get( place ).is_some_and( |speaker| speaker.page == page && speaker.is_backup && speaker.until > Instant::now() )
	}

	/// The agent is back: a page that only stood in for it stops. Says whether
	/// there was one.
	pub fn end_backup( &self , place: &Place ) -> bool {
		let mut all = self.all();
		let is_backup = all.get( place ).is_some_and( |speaker| speaker.is_backup );
		if is_backup {
			all.remove( place );
		}
		is_backup
	}

	pub fn is_spoken( &self , place: &Place ) -> bool {
		self.all().get( place ).is_some_and( |speaker| speaker.until > Instant::now() )
	}

	/// How long ago the page finished asking this question. With no version it
	/// is the last one it asked, whichever version that was.
	pub fn since_asked( &self , place: &Place , version: Option<u64> , question: &str ) -> Option<u32> {
		let all = self.all();
		let ( of , asked , at ) = all.get( place )?.asked.as_ref()?;
		let same = asked == question && version.is_none_or( |version| version == *of );
		same.then( || u32::try_from( at.elapsed().as_millis() ).unwrap_or( u32::MAX ) )
	}
}

/// How far the player's own game page has come in showing the moves.
#[schema( name = "VoiceScreenState" )]
pub enum Shows {
	/// The page has shown every move.
	Shown,
	/// The page is still showing a move: showing said when each part of it can be seen.
	Moving,
	/// A page is open and has stopped following. Go on without it.
	Behind,
	/// No page of the game is open, or it is hidden. Go on without it.
	NoPage,
}

/// What the player's screen shows.
#[schema( name = "VoiceScreen" )]
pub struct Screen {
	pub state: Shows,
	/// The last version the page has shown, or null with no page.
	pub version: Option<u64>,
	/// Whether something on it is still moving.
	pub moving: bool,
}

struct Page {
	version: u64,
	moving: bool,
	/// When it last came further.
	came: Instant,
	until: Instant,
}

#[derive( Default )]
struct Watched {
	pages: HashMap<String , Page>,
	/// The newest version of the table, and when it was first seen here.
	newest: Option<( u64 , Instant )>,
}

/// What the open pages of each player at a table have shown, so that a voice
/// does not run ahead of the screen. Kept in memory: a page says it again
/// every few seconds.
#[derive( Default )]
pub struct Screens( Mutex<HashMap<Place , Watched>> );

impl Screens {
	fn all( &self ) -> MutexGuard<'_ , HashMap<Place , Watched>> {
		self.0.lock().unwrap_or_else( |poisoned| poisoned.into_inner() )
	}

	/// A page says what it shows, or with `None` that it shows nothing now.
	pub fn report( &self , place: Place , page: &str , shows: Option<( u64 , bool )> ) {
		let now = Instant::now();
		let mut all = self.all();
		all.retain( |_ , watched| {
			watched.pages.retain( |_ , page| page.until > now );
			!watched.pages.is_empty()
		} );
		let Some( ( version , moving ) ) = shows else {
			if let Some( watched ) = all.get_mut( &place ) {
				watched.pages.remove( page );
			}
			return;
		};
		let pages = &mut all.entry( place ).or_default().pages;
		let same = pages.get( page ).filter( |page| ( page.version , page.moving ) == ( version , moving ) );
		let came = same.map_or( now , |page| page.came );
		pages.insert( page.to_string() , Page { version , moving , came , until: now + HOLDS } );
	}

	/// How long the page that has come least far has been showing the move
	/// after its version, or zero when it has not started.
	pub fn since_started( &self , place: &Place ) -> Duration {
		let all = self.all();
		let slowest = all.get( place ).and_then( |watched| watched.pages.values().min_by_key( |page| page.version ) );
		slowest.filter( |page| page.moving ).map_or( Duration::ZERO , |page| page.came.elapsed() )
	}

	/// Whether a page still has something to show or to say of a table that is at
	/// `version`.
	pub fn is_behind( &self , place: &Place , version: u64 ) -> bool {
		let now = Instant::now();
		let all = self.all();
		all.get( place ).is_some_and( |watched| watched.pages.values().any( |page| page.until > now && ( page.version < version || page.moving ) ) )
	}

	/// What is shown of a table that is at `version`. A page that has not come
	/// further for as long as `allowance` is not waited for.
	pub fn look( &self , place: &Place , version: u64 , allowance: Duration ) -> Screen {
		let now = Instant::now();
		let mut all = self.all();
		let no_page = Screen { state: Shows::NoPage , version: None , moving: false };
		let Some( watched ) = all.get_mut( place ) else { return no_page };
		watched.pages.retain( |_ , page| page.until > now );
		let since = match watched.newest {
			Some( ( newest , since ) ) if newest == version => since,
			_ => {
				watched.newest = Some( ( version , now ) );
				now
			}
		};
		let Some( least ) = watched.pages.values().map( |page| page.version ).min() else { return no_page };
		let behind: Vec<&Page> = watched.pages.values().filter( |page| page.version < version || page.moving ).collect();
		let state = if behind.is_empty() {
			Shows::Shown
		} else if behind.iter().any( |page| page.came.max( since ) + allowance > now ) {
			Shows::Moving
		} else {
			Shows::Behind
		};
		Screen { state , version: Some( least ) , moving: watched.pages.values().any( |page| page.moving ) }
	}
}

/// The last version each agent was told about, so that it hears every event
/// once.
#[derive( Default )]
pub struct Told( Mutex<HashMap<( Place , String ) , u64>> );

impl Told {
	/// Past this many it starts over: an agent then hears again what happened
	/// since the player last moved.
	const KEEPS: usize = 10_000;

	fn all( &self ) -> MutexGuard<'_ , HashMap<( Place , String ) , u64>> {
		self.0.lock().unwrap_or_else( |poisoned| poisoned.into_inner() )
	}

	pub fn last( &self , place: &Place , key: &str ) -> Option<u64> {
		self.all().get( &( place.clone() , key.to_string() ) ).copied()
	}

	pub fn tell( &self , place: &Place , key: &str , version: u64 ) {
		let mut all = self.all();
		if all.len() >= Told::KEEPS {
			all.clear();
		}
		all.insert( ( place.clone() , key.to_string() ) , version );
	}
}

/// An agent that has been away for this long has left the game: the page does
/// not begin to speak in its place.
const LEFT_AFTER: Duration = Duration::from_secs( 30 * 60 );
/// An agent that has called within this time is playing with the player. Its
/// longest wait takes most of a minute.
const AGENT_NEAR: Duration = Duration::from_secs( 90 );
/// What is known of a place is dropped after this long without news.
const FORGET_AFTER: Duration = Duration::from_secs( 6 * 60 * 60 );

/// A question that is open, and how far the asking has come.
#[derive( Clone , Copy , PartialEq , Eq , Debug )]
pub struct Open {
	pub first: Instant,
	/// When the last ask was over, or will be.
	pub latest: Instant,
	/// How many prompts came after the first ask.
	pub done: usize,
	/// Whether the helper was told that it has become a long silence.
	pub is_long: bool,
}

struct Silence {
	version: u64,
	question: String,
	open: Open,
	/// By when the agent should have come back.
	due: Option<Instant>,
	/// Until when the agent is telling the player what it was told last.
	tells: Option<Instant>,
	/// When an agent was here last.
	agent: Option<Instant>,
	seen: Instant,
}

/// How long each open question has been without an answer, and whether the
/// agent that asks it has gone. Kept in memory.
#[derive( Default )]
pub struct Silences( Mutex<HashMap<Place , Silence>> );

impl Silences {
	fn all( &self ) -> MutexGuard<'_ , HashMap<Place , Silence>> {
		self.0.lock().unwrap_or_else( |poisoned| poisoned.into_inner() )
	}

	/// The question that is open now. A new one starts from nothing.
	pub fn open( &self , place: &Place , version: u64 , question: &str , now: Instant ) -> Open {
		let mut all = self.all();
		all.retain( |_ , silence| silence.seen + FORGET_AFTER > now );
		let fresh = Open { first: now , latest: now , done: 0 , is_long: false };
		let silence = all.entry( place.clone() ).or_insert_with( || Silence { version , question: question.to_string() , open: fresh , due: None , tells: None , agent: None , seen: now } );
		silence.seen = now;
		if ( silence.version , silence.question.as_str() ) != ( version , question ) {
			( silence.version , silence.question , silence.open ) = ( version , question.to_string() , fresh );
		}
		silence.open
	}

	/// How long this question has been open, if it is the one that is.
	pub fn since_first( &self , place: &Place , version: u64 , question: &str ) -> Option<Duration> {
		let all = self.all();
		let silence = all.get( place ).filter( |silence| ( silence.version , silence.question.as_str() ) == ( version , question ) )?;
		Some( silence.open.first.elapsed() )
	}

	/// Changes how far the asking of the open question has come.
	pub fn change( &self , place: &Place , change: impl FnOnce( &mut Open ) ) {
		if let Some( silence ) = self.all().get_mut( place ) {
			change( &mut silence.open );
		}
	}

	/// The agent is here, or with a time, should be back by then. `tells` is until
	/// when it is telling the news it has just got.
	pub fn expect_agent( &self , place: &Place , due: Option<Instant> , tells: Option<Instant> ) {
		let now = Instant::now();
		let fresh = Open { first: now , latest: now , done: 0 , is_long: false };
		let mut all = self.all();
		let silence = all.entry( place.clone() ).or_insert_with( || Silence { version: 0 , question: String::new() , open: fresh , due: None , tells: None , agent: None , seen: now } );
		( silence.due , silence.tells , silence.agent , silence.seen ) = ( due , tells , Some( now ) , now );
	}

	/// Whether an agent is telling the player something right now.
	pub fn is_telling( &self , place: &Place , now: Instant ) -> bool {
		self.all().get( place ).and_then( |silence| silence.tells ).is_some_and( |until| until > now )
	}

	/// Whether an agent plays with the player here: it has been heard from, and
	/// not too long ago.
	pub fn has_agent( &self , place: &Place , now: Instant ) -> bool {
		let all = self.all();
		all.get( place ).and_then( |silence| silence.agent ).is_some_and( |seen| now.saturating_duration_since( seen ) < AGENT_NEAR )
	}

	/// How long the agent has been overdue, when the page may stand in for it.
	pub fn overdue( &self , place: &Place , now: Instant ) -> Option<Duration> {
		let due = self.all().get( place )?.due?;
		now.checked_duration_since( due ).filter( |late| !late.is_zero() && *late < LEFT_AFTER )
	}
}

#[cfg( test )]
mod tests {
	use super::*;

	#[test]
	fn one_page_speaks_until_it_lets_go() {
		let speakers = Speakers::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		assert!( !speakers.is_spoken( &place ) );
		assert!( speakers.claim( place.clone() , "a" , None , false ) );
		assert!( !speakers.claim( place.clone() , "b" , None , false ) );
		assert!( speakers.claim( place.clone() , "a" , Some( ( 3 , "roll".into() ) ) , false ) );
		assert!( speakers.since_asked( &place , Some( 3 ) , "roll" ).is_some() );
		assert!( speakers.since_asked( &place , Some( 4 ) , "roll" ).is_none() );
		speakers.release( &place , "b" );
		assert!( speakers.is_spoken( &place ) );
		speakers.release( &place , "a" );
		assert!( speakers.claim( place , "b" , None , false ) );
	}

	#[test]
	fn a_page_that_stands_in_stops_when_the_agent_is_back() {
		let speakers = Speakers::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		assert!( speakers.claim( place.clone() , "a" , None , false ) && !speakers.end_backup( &place ) );
		assert!( speakers.claim( place.clone() , "a" , None , true ) && speakers.is_backup( &place , "a" ) );
		assert!( speakers.end_backup( &place ) && !speakers.is_spoken( &place ) );
	}

	#[test]
	fn an_open_question_keeps_its_time_and_a_new_one_starts_over() {
		let silences = Silences::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		let start = Instant::now();
		let later = start + Duration::from_secs( 40 );
		silences.open( &place , 3 , "roll" , start );
		silences.change( &place , |open| open.done = 2 );
		let same = silences.open( &place , 3 , "roll" , later );
		assert_eq!( ( same.first , same.done ) , ( start , 2 ) );
		let new = silences.open( &place , 4 , "roll" , later );
		assert_eq!( ( new.first , new.done ) , ( later , 0 ) );
	}

	#[test]
	fn an_agent_is_overdue_until_it_has_left_or_is_back() {
		let silences = Silences::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		let start = Instant::now();
		let at = |seconds: u64| silences.overdue( &place , start + Duration::from_secs( seconds ) ).is_some();
		assert!( !at( 60 ) , "no agent was ever here" );
		silences.expect_agent( &place , Some( start + Duration::from_secs( 20 ) ) , None );
		assert_eq!( ( at( 10 ) , at( 21 ) , at( 40 * 60 ) ) , ( false , true , false ) );
		silences.expect_agent( &place , None , None );
		assert!( !at( 21 ) );
	}

	#[test]
	fn a_voice_waits_for_the_screen_and_not_for_ever() {
		let screens = Screens::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		let long = Duration::from_secs( 60 );
		let look = |version , allowance| screens.look( &place , version , allowance ).state;
		assert_eq!( look( 5 , long ) , Shows::NoPage );
		screens.report( place.clone() , "a" , Some( ( 4 , true ) ) );
		assert_eq!( look( 5 , long ) , Shows::Moving );
		assert_eq!( look( 5 , Duration::ZERO ) , Shows::Behind );
		screens.report( place.clone() , "a" , Some( ( 5 , true ) ) );
		assert_eq!( look( 5 , long ) , Shows::Moving , "it still settles" );
		screens.report( place.clone() , "a" , Some( ( 5 , false ) ) );
		assert_eq!( look( 5 , long ) , Shows::Shown );
		screens.report( place.clone() , "b" , Some( ( 4 , false ) ) );
		assert_eq!( look( 5 , long ) , Shows::Moving , "every open page counts" );
		screens.report( place.clone() , "b" , None );
		assert_eq!( look( 5 , long ) , Shows::Shown );
		screens.report( place.clone() , "a" , None );
		assert_eq!( look( 5 , long ) , Shows::NoPage );
	}

	#[test]
	fn a_page_that_spoke_for_itself_is_no_stand_in() {
		let speakers = Speakers::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		assert!( speakers.claim( place.clone() , "a" , None , false ) );
		assert!( !speakers.is_backup( &place , "a" ) , "it has to ask anew, and only an agent that is overdue lets it" );
		assert!( speakers.claim( place.clone() , "a" , None , true ) && speakers.is_backup( &place , "a" ) );
		assert!( !speakers.is_backup( &place , "b" ) );
	}

	#[test]
	fn an_agent_is_telling_until_it_is_back_or_its_time_is_over() {
		let silences = Silences::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		let now = Instant::now();
		assert!( !silences.is_telling( &place , now ) && !silences.has_agent( &place , now ) );
		silences.expect_agent( &place , None , Some( now + Duration::from_secs( 5 ) ) );
		assert!( silences.is_telling( &place , now ) && silences.has_agent( &place , now ) );
		assert!( !silences.is_telling( &place , now + Duration::from_secs( 6 ) ) , "a limit, or a lost agent would stop the game" );
		assert!( !silences.has_agent( &place , now + Duration::from_secs( 200 ) ) );
		silences.expect_agent( &place , None , None );
		assert!( !silences.is_telling( &place , Instant::now() ) );
	}

	#[test]
	fn a_page_is_behind_while_it_shows_or_says_a_move() {
		let screens = Screens::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		assert!( !screens.is_behind( &place , 3 ) , "with no page there is nothing to wait for" );
		screens.report( place.clone() , "a" , Some( ( 2 , false ) ) );
		assert!( screens.is_behind( &place , 3 ) );
		screens.report( place.clone() , "a" , Some( ( 3 , true ) ) );
		assert!( screens.is_behind( &place , 3 ) , "it is still saying the last line" );
		screens.report( place.clone() , "a" , Some( ( 3 , false ) ) );
		assert!( !screens.is_behind( &place , 3 ) );
	}
}
