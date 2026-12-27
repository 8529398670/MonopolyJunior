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
	pub fn claim( &self , place: Place , page: &str , asked: Option<( u64 , String )> ) -> bool {
		let now = Instant::now();
		let mut all = self.all();
		all.retain( |_ , speaker| speaker.until > now );
		if all.get( &place ).is_some_and( |speaker| speaker.page != page ) {
			return false;
		}
		let speaker = all.entry( place ).or_insert_with( || Speaker { page: page.to_string() , until: now , asked: None } );
		speaker.until = now + HOLDS;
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

#[cfg( test )]
mod tests {
	use super::*;

	#[test]
	fn one_page_speaks_until_it_lets_go() {
		let speakers = Speakers::default();
		let place = ( "home".to_string() , "g".to_string() , 1 );
		assert!( !speakers.is_spoken( &place ) );
		assert!( speakers.claim( place.clone() , "a" , None ) );
		assert!( !speakers.claim( place.clone() , "b" , None ) );
		assert!( speakers.claim( place.clone() , "a" , Some( ( 3 , "roll".into() ) ) ) );
		assert!( speakers.since_asked( &place , Some( 3 ) , "roll" ).is_some() );
		assert!( speakers.since_asked( &place , Some( 4 ) , "roll" ).is_none() );
		speakers.release( &place , "b" );
		assert!( speakers.is_spoken( &place ) );
		speakers.release( &place , "a" );
		assert!( speakers.claim( place , "b" , None ) );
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
}
