//! What the game does while a question stays without an answer. One plan for
//! each account, which the page, a live call and every agent follow, so that a
//! silence never ends the asking.
//!
//! A mode with a time limit still makes the default move after its number of
//! asks. The waits of this plan count while a question stays open.

use std::time::{ Duration , Instant };

use macros::schema;

use crate::errors::{ Refusal , invalid_field };
use crate::speakers::Open;

/// The most steps a plan may have, and how long a step's own words may be.
const STEPS: usize = 8;
const WORDS: usize = 160;

/// What the game does after some silence.
#[schema( name = "SilenceDoes" )]
pub enum Does {
	/// Asks the question again.
	Again,
	/// Asks it in other words.
	OtherWords,
	/// Cheers the player on and asks. A real choice, such as a stall, is asked plainly.
	Cheer,
	/// Says that the game is still here, and asks.
	CheckIn,
	/// Shows a note to the helper, and says nothing to the player.
	Note,
}

#[derive( PartialEq , Eq )]
#[schema( name = "SilenceStep" )]
pub struct Step {
	/// How long the silence lasts before it, in seconds, 3 to 300. Null is the usual time to answer.
	pub after_seconds: Option<u32>,
	pub does: Does,
	/// What to say in place of the game's own words, up to 160 characters, or empty. {name} is the
	/// player. Without a question in it, the open question follows.
	#[serde( default )]
	pub words: String,
}

/// How soon the game goes on asking.
#[schema( name = "SilencePreset" )]
pub enum Preset {
	/// Longer gaps.
	Patient,
	Normal,
	/// Shorter gaps.
	Moving,
	/// Steps or times that a helper has set.
	Own,
}

/// What follows a long silence.
#[schema( name = "SilenceAfter" )]
pub enum After {
	/// The game goes on asking, less often.
	KeepAsking,
	/// The game makes the default move.
	PlayOn,
	/// The game pauses.
	Pause,
}

/// What the game does while nobody answers.
#[derive( PartialEq , Eq )]
#[schema( name = "SilencePlan" )]
#[serde( default )]
pub struct Plan {
	pub preset: Preset,
	/// What it does, one after the other.
	pub steps: Vec<Step>,
	/// After the last step, the steps from the second one on come round again, this many seconds apart.
	pub repeat_seconds: u32,
	/// After this many minutes it is a long silence, and the helper sees a note.
	pub long_minutes: u32,
	pub long_does: After,
	/// How many seconds apart the asks are in a long silence.
	pub long_every_seconds: u32,
	/// How many seconds a sound may hold back the next ask.
	pub hold_seconds: u32,
	/// Whether the open game page asks by itself when the agent has gone quiet.
	pub backup: bool,
}

impl Default for Plan {
	fn default() -> Plan {
		let mut plan = Plan {
			preset: Preset::Normal,
			steps: Vec::new(),
			repeat_seconds: 0,
			long_minutes: 5,
			long_does: After::KeepAsking,
			long_every_seconds: 0,
			hold_seconds: 15,
			backup: true,
		};
		plan.use_preset( Preset::Normal );
		plan
	}
}

/// Some of a plan; what is left out stays.
#[derive( Default )]
#[schema( name = "SilenceChange" )]
pub struct Change {
	/// patient, normal or moving: sets the steps and the gaps. It comes first, so that anything sent
	/// with it still counts.
	#[field( omit )]
	pub preset: Option<Preset>,
	/// The whole list of steps, 1 to 8. At least one of them asks.
	#[field( omit , max_items = 8 , error = "steps must be at most 8" )]
	pub steps: Option<Vec<Step>>,
	/// Seconds between the asks after the last step, 5 to 300.
	#[field( omit , minimum = 5 , maximum = 300 , error = "repeat_seconds must be 5 to 300" )]
	pub repeat_seconds: Option<u32>,
	/// Minutes until it is a long silence, 1 to 60.
	#[field( omit , minimum = 1 , maximum = 60 , error = "long_minutes must be 1 to 60" )]
	pub long_minutes: Option<u32>,
	#[field( omit )]
	pub long_does: Option<After>,
	/// Seconds between the asks in a long silence, 10 to 600.
	#[field( omit , minimum = 10 , maximum = 600 , error = "long_every_seconds must be 10 to 600" )]
	pub long_every_seconds: Option<u32>,
	/// Seconds a sound may hold back the next ask, 3 to 60.
	#[field( omit , minimum = 3 , maximum = 60 , error = "hold_seconds must be 3 to 60" )]
	pub hold_seconds: Option<u32>,
	/// Whether the open game page asks by itself when the agent has gone quiet.
	#[field( omit )]
	pub backup: Option<bool>,
}

/// One thing to do in a silence, with its words.
#[schema( name = "SilencePrompt" )]
pub struct Prompt {
	/// How long the silence lasts before it, in milliseconds.
	pub after_ms: u32,
	pub does: Does,
	/// What to say, or empty for a note.
	pub text: String,
	pub prompts_yes: bool,
}

/// The plan for the question that is open, for the page that asks it.
#[schema( name = "SilencePrompts" )]
pub struct Prompts {
	pub steps: Vec<Prompt>,
	/// These come round after the steps.
	pub repeat: Vec<Prompt>,
	/// For a live call: what to say once repeated words that were no answer are over. Each has the
	/// question that is open, and for rolling may end with a reminder to say yes.
	pub heard: Vec<String>,
	/// Whether heard has "say yes" in it.
	pub heard_prompts_yes: bool,
	pub long_ms: u32,
	pub long_every_ms: u32,
	pub long_does: After,
	pub hold_ms: u32,
	pub backup: bool,
}

/// The gaps of a preset, in seconds: before the cheer, before the check-in,
/// between the repeats, and in a long silence.
fn gaps( preset: Preset ) -> Option<[ u32; 4 ]> {
	match preset {
		Preset::Patient => Some( [ 30 , 40 , 45 , 90 ] ),
		Preset::Normal => Some( [ 15 , 20 , 25 , 60 ] ),
		Preset::Moving => Some( [ 8 , 10 , 12 , 30 ] ),
		Preset::Own => None,
	}
}

impl Does {
	pub fn asks( self ) -> bool {
		self != Does::Note
	}
}

impl Plan {
	fn use_preset( &mut self , preset: Preset ) {
		let Some( [ cheer , check_in , repeat , long ] ) = gaps( preset ) else { return };
		let step = |after_seconds: Option<u32> , does: Does| Step { after_seconds , does , words: String::new() };
		self.preset = preset;
		self.steps = vec![ step( None , Does::OtherWords ) , step( Some( cheer ) , Does::Cheer ) , step( Some( check_in ) , Does::CheckIn ) ];
		( self.repeat_seconds , self.long_every_seconds ) = ( repeat , long );
	}

	/// The preset these steps and gaps are, or `Own`.
	fn named( &self ) -> Preset {
		let is_same = |preset: &Preset| {
			let mut other = self.clone();
			other.use_preset( *preset );
			( &other.steps , other.repeat_seconds , other.long_every_seconds ) == ( &self.steps , self.repeat_seconds , self.long_every_seconds )
		};
		[ Preset::Patient , Preset::Normal , Preset::Moving ].into_iter().find( is_same ).unwrap_or( Preset::Own )
	}

	/// The plan with a change to it, or why the change cannot be.
	pub fn with( &self , change: Change ) -> Result<Plan , Refusal> {
		let mut plan = self.clone();
		if let Some( preset ) = change.preset {
			plan.use_preset( preset );
		}
		if let Some( steps ) = change.steps {
			plan.steps = clean( steps )?;
		}
		plan.repeat_seconds = change.repeat_seconds.unwrap_or( plan.repeat_seconds );
		plan.long_minutes = change.long_minutes.unwrap_or( plan.long_minutes );
		plan.long_does = change.long_does.unwrap_or( plan.long_does );
		plan.long_every_seconds = change.long_every_seconds.unwrap_or( plan.long_every_seconds );
		plan.hold_seconds = change.hold_seconds.unwrap_or( plan.hold_seconds );
		plan.backup = change.backup.unwrap_or( plan.backup );
		plan.preset = plan.named();
		Ok( plan )
	}

	/// The steps that come round after the last one: all but the first, unless
	/// nothing would be asked then. Notes are not shown over and over.
	pub fn rounds( &self ) -> Vec<&Step> {
		let asking = |from: usize| self.steps.iter().skip( from ).filter( |step| step.does.asks() ).collect::<Vec<_>>();
		let later = asking( 1 );
		if later.is_empty() { asking( 0 ) } else { later }
	}
}

fn clean( mut steps: Vec<Step> ) -> Result<Vec<Step> , Refusal> {
	let bad = |why: &str| Err( invalid_field( "steps" , why ) );
	if steps.len() > STEPS || !steps.iter().any( |step| step.does.asks() ) {
		return bad( "steps must be 1 to 8, with one at least that asks" );
	}
	for step in &mut steps {
		if step.after_seconds.is_some_and( |after| !( 3..=300 ).contains( &after ) ) {
			return bad( "after_seconds must be 3 to 300, or null" );
		}
		step.words = step.words.split_whitespace().collect::<Vec<_>>().join( " " );
		if step.words.chars().count() > WORDS {
			return bad( "words must be at most 160 characters" );
		}
		if step.words.replace( "{name}" , "" ).contains( [ '{' , '}' ] ) {
			return bad( "words may have only {name} in braces" );
		}
	}
	Ok( steps )
}

/// What to do next in a silence.
pub enum Due<'a> {
	Say( &'a Prompt ),
	/// It has become a long silence: the helper is told once.
	Long,
	/// The default move.
	PlayOn,
	Pause,
}

/// The number of asks and the wait of a mode with a time limit.
pub struct Limit {
	pub asks: u32,
	pub wait_ms: u32,
}

impl Prompts {
	/// What to do next for a question that is open, and when. With a limit it
	/// is that many asks, each with the same wait, and then the default move.
	/// `begin` in static/js/voice.js does the same on the page.
	pub fn due( &self , open: &Open , limit: Option<&Limit> ) -> ( Instant , Due<'_> ) {
		let after = |ms: u32| open.latest + Duration::from_millis( ms.into() );
		if let Some( limit ) = limit {
			let mut asking = self.steps.iter().chain( &self.repeat ).filter( |prompt| prompt.does.asks() );
			let next = asking.nth( open.done ).filter( |_| open.done + 1 < limit.asks as usize );
			return ( after( limit.wait_ms ) , next.map_or( Due::PlayOn , Due::Say ) );
		}
		if open.is_long && self.long_does != After::KeepAsking {
			return ( open.latest , if self.long_does == After::Pause { Due::Pause } else { Due::PlayOn } );
		}
		let long_at = open.first + Duration::from_millis( self.long_ms.into() );
		match self.next( open.done , open.is_long ).map( |( prompt , ms )| ( after( ms ) , Due::Say( prompt ) ) ) {
			Some( next ) if open.is_long || next.0 < long_at => next,
			_ => ( long_at , Due::Long ),
		}
	}

	/// What comes after `done` prompts since the question was first asked, and
	/// how long after the last one it comes. In a long silence the gap is longer.
	pub fn next( &self , done: usize , is_long: bool ) -> Option<( &Prompt , u32 )> {
		let prompt = match done.checked_sub( self.steps.len() ) {
			None => &self.steps[ done ],
			Some( _ ) if self.repeat.is_empty() => return None,
			Some( round ) => &self.repeat[ round % self.repeat.len() ],
		};
		Some( ( prompt , if is_long { prompt.after_ms.max( self.long_every_ms ) } else { prompt.after_ms } ) )
	}
}

#[cfg( test )]
mod tests {
	use super::*;

	fn step( after_seconds: Option<u32> , does: Does , words: &str ) -> Step {
		Step { after_seconds , does , words: words.into() }
	}

	#[test]
	fn a_preset_sets_the_gaps_and_a_change_makes_it_their_own() {
		let plan = Plan::default();
		assert_eq!( ( plan.preset , plan.repeat_seconds , plan.long_every_seconds , plan.steps.len() ) , ( Preset::Normal , 25 , 60 , 3 ) );
		let kept = plan.with( Change { hold_seconds: Some( 8 ) , long_does: Some( After::Pause ) , ..Change::default() } ).unwrap();
		assert_eq!( kept.preset , Preset::Normal );
		let sooner = kept.with( Change { preset: Some( Preset::Moving ) , ..Change::default() } ).unwrap();
		assert_eq!( ( sooner.preset , sooner.repeat_seconds , sooner.hold_seconds , sooner.long_does ) , ( Preset::Moving , 12 , 8 , After::Pause ) );
		let own = sooner.with( Change { repeat_seconds: Some( 14 ) , ..Change::default() } ).unwrap();
		assert_eq!( own.preset , Preset::Own );
		assert_eq!( own.with( Change { repeat_seconds: Some( 12 ) , ..Change::default() } ).unwrap().preset , Preset::Moving );
	}

	#[test]
	fn a_plan_always_asks_and_its_times_have_limits() {
		let with = |steps: Vec<Step>| Plan::default().with( Change { steps: Some( steps ) , ..Change::default() } );
		assert!( with( vec![] ).is_err() );
		assert!( with( vec![ step( Some( 10 ) , Does::Note , "" ) ] ).is_err() );
		assert!( with( vec![ step( Some( 2 ) , Does::Again , "" ) ] ).is_err() );
		assert!( with( vec![ step( Some( 301 ) , Does::Again , "" ) ] ).is_err() );
		assert!( with( vec![ step( None , Does::Again , "Hi {who}!" ) ] ).is_err() );
		assert!( with( vec![ step( None , Does::Again , &"a".repeat( 161 ) ) ] ).is_err() );
		assert!( with( vec![ step( None , Does::Again , "" ); 9 ] ).is_err() );
		assert_eq!( with( vec![ step( None , Does::Again , "  Hi   {name}! " ) ] ).unwrap().steps[ 0 ].words , "Hi {name}!" );
	}

	#[test]
	fn the_rounds_leave_out_the_first_step_and_the_notes() {
		let does = |steps: Vec<Step>| {
			let plan = Plan::default().with( Change { steps: Some( steps ) , ..Change::default() } ).unwrap();
			plan.rounds().iter().map( |step| step.does ).collect::<Vec<_>>()
		};
		assert_eq!( Plan::default().rounds().len() , 2 );
		assert_eq!( does( vec![ step( None , Does::Again , "" ) , step( Some( 9 ) , Does::Note , "" ) , step( Some( 9 ) , Does::Cheer , "" ) ] ) , [ Does::Cheer ] );
		assert_eq!( does( vec![ step( None , Does::Again , "" ) , step( Some( 9 ) , Does::Note , "" ) ] ) , [ Does::Again ] );
	}

	fn prompts( long_does: After ) -> Prompts {
		let prompt = |after_ms: u32 , text: &str| Prompt { after_ms , does: Does::Again , text: text.into() , prompts_yes: false };
		Prompts {
			steps: vec![ prompt( 6_000 , "a" ) , prompt( 15_000 , "b" ) ],
			repeat: vec![ prompt( 25_000 , "c" ) , prompt( 25_000 , "d" ) ],
			heard_prompts_yes: false,
			heard: Vec::new(),
			long_ms: 300_000,
			long_every_ms: 60_000,
			long_does,
			hold_ms: 15_000,
			backup: true,
		}
	}

	/// Plays a silence through, with asks that take no time: the second and
	/// what came at each point.
	fn play( prompts: &Prompts , limit: Option<&Limit> , until: u64 ) -> Vec<( u64 , String )> {
		let start = Instant::now();
		let mut open = Open { first: start , latest: start , done: 0 , is_long: false };
		let mut out = Vec::new();
		loop {
			let ( at , due ) = prompts.due( &open , limit );
			let second = at.max( open.latest ).duration_since( start ).as_secs();
			if second > until {
				return out;
			}
			let ( text , is_over ) = match due {
				Due::Say( prompt ) => ( prompt.text.as_str() , false ),
				Due::Long => ( "long" , false ),
				Due::PlayOn => ( "play on" , true ),
				Due::Pause => ( "pause" , true ),
			};
			out.push( ( second , text.to_string() ) );
			match due {
				Due::Long => open.is_long = true,
				_ => open.done += 1,
			}
			open.latest = at.max( open.latest );
			if is_over {
				return out;
			}
		}
	}

	#[test]
	fn a_silence_is_never_left_alone() {
		let said = play( &prompts( After::KeepAsking ) , None , 12 * 60 );
		assert_eq!( said.iter().take( 4 ).map( |( at , text )| ( *at , text.as_str() ) ).collect::<Vec<_>>() , [ ( 6 , "a" ) , ( 21 , "b" ) , ( 46 , "c" ) , ( 71 , "d" ) ] );
		assert_eq!( said.iter().filter( |( _ , text )| text == "long" ).collect::<Vec<_>>() , [ &( 300 , "long".to_string() ) ] );
		assert!( said.windows( 2 ).all( |two| two[ 1 ].0 - two[ 0 ].0 <= 60 ) && said.last().unwrap().0 > 11 * 60 , "{said:?}" );
	}

	#[test]
	fn a_long_silence_can_play_on_or_pause() {
		for ( does , last ) in [ ( After::PlayOn , "play on" ) , ( After::Pause , "pause" ) ] {
			assert_eq!( play( &prompts( does ) , None , 3_600 ).last().unwrap() , &( 300 , last.to_string() ) );
		}
	}

	#[test]
	fn a_time_limit_still_ends_the_asking() {
		let limit = |asks: u32| Limit { asks , wait_ms: 6_000 };
		let said = |asks: u32| play( &prompts( After::KeepAsking ) , Some( &limit( asks ) ) , 3_600 );
		assert_eq!( said( 1 ) , [ ( 6 , "play on".to_string() ) ] );
		assert_eq!( said( 3 ) , [ ( 6 , "a".to_string() ) , ( 12 , "b".to_string() ) , ( 18 , "play on".to_string() ) ] );
	}

	#[test]
	fn the_prompts_never_run_out() {
		let prompts = prompts( After::KeepAsking );
		let texts: String = ( 0..6 ).map( |done| prompts.next( done , false ).unwrap().0.text.clone() ).collect();
		assert_eq!( texts , "abcdcd" );
		assert_eq!( ( prompts.next( 0 , false ).unwrap().1 , prompts.next( 9_999 , false ).unwrap().1 , prompts.next( 9_999 , true ).unwrap().1 ) , ( 6_000 , 25_000 , 60_000 ) );
	}
}
