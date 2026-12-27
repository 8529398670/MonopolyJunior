//! Which open page speaks the questions of a player at a table. Only one
//! does, and an agent that asks for the questions is told so, so that nobody
//! hears a question twice. Kept in memory: a page says it again every few
//! seconds.

use std::collections::HashMap;
use std::sync::{ Mutex , MutexGuard };
use std::time::{ Duration , Instant };

/// A page that has said nothing for this long is not speaking any more.
const HOLDS: Duration = Duration::from_secs( 20 );

/// The instance, the table and the player.
type Place = ( String , String , u64 );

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
}
