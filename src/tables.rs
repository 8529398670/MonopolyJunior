//! Runs the computer players: one thread at most for each table where the
//! computer has a move to make, a pause before every move so people can watch.

use std::collections::{ HashMap , HashSet };
use std::sync::{ Arc , Mutex , Weak };
use std::time::{ Duration , Instant };

use crate::app::App;
use crate::errors::Result;
use crate::engine::{ LogEntry , Phase , State };
use crate::models::games::{ self , Game };
use crate::models::voice::{ self , Sync , Talker };

/// The change topic of every table in an instance.
pub const TOPIC: &str = "games";

/// The tables a thread is playing at, by instance and game.
#[derive( Default )]
pub struct Runners( Mutex<HashSet<( String , String )>> );

impl Runners {
	fn running( &self ) -> std::sync::MutexGuard<'_ , HashSet<( String , String )>> {
		self.0.lock().unwrap_or_else( |poisoned| poisoned.into_inner() )
	}
}

/// Starts the table's thread if the computer has a move and none is running.
/// Every change and every look at a table calls it, so a restarted server
/// picks a game up again when someone opens it.
pub fn kick( app: &Arc<App> , scope: &str , game: &Game ) {
	if !game.bot_due() {
		return;
	}
	let table = ( scope.to_string() , game.id.clone() );
	if !app.runners.running().insert( table.clone() ) {
		return;
	}
	let weak = Arc::downgrade( app );
	let spawned = std::thread::Builder::new().name( "table".into() ).spawn( {
		let table = table.clone();
		move || run( &weak , &table )
	} );
	if let Err( err ) = spawned {
		app.runners.running().remove( &table );
		app.system_warning( &format!( "the computer players could not start: {err}" ) );
	}
}

fn run( app: &Weak<App> , table: &( String , String ) ) {
	let result = play( app , table );
	let Some( app ) = app.upgrade() else { return };
	app.runners.running().remove( table );
	match result {
		// A move that landed between the last look and now is caught here.
		Ok( () ) => {
			if let Ok( Some( game ) ) = look( &app , table ) {
				kick( &app , &table.0 , &game );
			}
		}
		Err( err ) => app.system_warning( &format!( "a computer player stopped: {err:#}" ) ),
	}
}

fn play( app: &Weak<App> , table: &( String , String ) ) -> Result<()> {
	loop {
		// Nothing of the server is held through the pause, so a stop or an
		// instance going offline does not wait for it.
		let Some( game ) = app.upgrade().map( |app| look( &app , table ) ).transpose()?.flatten() else {
			return Ok( () );
		};
		if !game.bot_due() {
			return Ok( () );
		}
		std::thread::sleep( pause_before_next( &game ) );
		let until = Instant::now() + VOICE_MOST;
		while Instant::now() < until && app.upgrade().map( |app| is_told( &app , table , &game ) ).transpose()? == Some( true ) {
			std::thread::sleep( VOICE_LOOK );
		}
		let Some( app ) = app.upgrade() else { return Ok( () ) };
		let Some( scope ) = app.instances.enter( &table.0 )? else { return Ok( () ) };
		let moved = scope.store.write( |tx| match games::get( tx , &table.1 ) {
			// Someone changed the table meanwhile: what they did stays up its
			// full time too.
			Ok( now ) if now.version() != game.version() => Ok( false ),
			Ok( _ ) => Ok( games::bot_step( tx , &table.1 )?.is_some() ),
			Err( _ ) => Ok( false ),
		} )?;
		if moved {
			app.changes.publish( &table.0 , TOPIC );
		}
	}
}

/// The longest a table waits for a voice to finish, and how often it looks.
const VOICE_MOST: Duration = Duration::from_secs( 20 );
const VOICE_LOOK: Duration = Duration::from_millis( 100 );

/// Whether somebody at the table is still being told of the last move, and
/// wants the board to wait for that: by a page that speaks, which shows and
/// says one step after the other, or by an agent that has not come back yet.
fn is_told( app: &App , table: &( String , String ) , game: &Game ) -> Result<bool> {
	let Some( scope ) = app.instances.enter( &table.0 )? else { return Ok( false ) };
	let now = Instant::now();
	for user_id in game.seats.iter().filter( |seat| !seat.bot ).map( |seat| seat.user_id ) {
		let place = ( table.0.clone() , table.1.clone() , user_id );
		let is_telling = app.silences.is_telling( &place , now ) || app.speakers.is_spoken( &place ) && app.screens.is_behind( &place , game.version() );
		if !is_telling {
			continue;
		}
		let settings = scope.store.read( |tx| voice::settings( tx , user_id ) )?;
		if settings.on && settings.sync == Sync::BoardWaits && settings.talker != Talker::Nobody {
			return Ok( true );
		}
	}
	Ok( false )
}

/// How long the computer waits before its next move: the table's pace, or as
/// long as the page takes to show the last move and a moment more. The two
/// fastest speeds do not wait for the page, which catches up by itself.
pub fn pause_before_next( game: &Game ) -> Duration {
	let pace = u64::from( game.pace_ms );
	if let Some( beat ) = beat_ms( pace ) {
		let quarters = game.state.as_ref().map_or( 0 , show_quarter_beats );
		return Duration::from_millis( ( quarters + 4 ).max( 8 ) * beat / 4 );
	}
	// In tenths, as pace() in static/js/table.js has them.
	let tenths = match pace {
		2500 => 10,
		4000 => 17,
		6000 => 26,
		_ => return Duration::from_millis( pace ),
	};
	let shown = game.state.as_ref().map_or( 0 , show_ms ) * tenths / 10;
	Duration::from_millis( pace.max( shown + pace / 4 ) )
}

/// How long one thing stays by itself at the speeds that show one thing at a
/// time, as static/js/steady.js has it.
fn beat_ms( pace: u64 ) -> Option<u64> {
	match pace {
		10_000 => Some( 1200 ),
		15_000 => Some( 2000 ),
		25_000 => Some( 3000 ),
		_ => None,
	}
}

/// How long the last move takes at those speeds, in quarters of a beat: the
/// most that step() and arrive() in static/js/steady.js can need.
fn show_quarter_beats( state: &State ) -> u64 {
	let around = state.park.spaces().len() as u64;
	let lines: u64 = state.log.iter().filter( |entry| entry.v == state.version ).map( |entry| quarter_beats( entry , around ) ).sum();
	// Then the round, the side panel, whose turn it is, and their two marks. A
	// turn that waits for a choice goes on: the side panel, Roll and the status.
	match ( lines , state.phase ) {
		( 0 , _ ) => 0,
		( _ , Phase::Choose | Phase::Buy ) => lines + 12,
		_ => lines + 20,
	}
}

/// One line at those speeds, in quarters of a beat.
fn quarter_beats( entry: &LogEntry , around: u64 ) -> u64 {
	match entry.kind.as_str() {
		"started" => 0,
		_ if is_whole_board( entry ) => 0,
		"rolled" | "pocket_money" => 12,
		"moved" if is_carried( entry ) => 12,
		"moved" => steps( entry , around ).min( 8 ) * 3 + 4,
		"card" => 20,
		"paid_rent" | "well" | "bought" | "short" | "show" | "puddle" | "free_stall" => 16,
		_ => 4,
	}
}

/// Whether the page puts a whole board back at once for this line.
fn is_whole_board( entry: &LogEntry ) -> bool {
	[ "undo" , "redo" , "back" , "late" , "restarted" ].contains( &entry.kind.as_str() )
}

fn is_carried( entry: &LogEntry ) -> bool {
	entry.args[ "carried" ].as_bool() == Some( true )
}

/// How many spaces a move goes over.
fn steps( entry: &LogEntry , around: u64 ) -> u64 {
	let at = |name: &str| entry.args[ name ].as_u64().unwrap_or( 0 );
	( at( "to" ) + around - at( "from" ) ) % around
}

/// How long the page takes to show the last move at the usual speed: the
/// waits of step() in static/js/table.js.
fn show_ms( state: &State ) -> u64 {
	let around = state.park.spaces().len() as u64;
	state.log.iter().filter( |entry| entry.v == state.version ).map( |entry| usual_ms( entry , around ) ).sum()
}

/// One line at the usual speed, in milliseconds.
fn usual_ms( entry: &LogEntry , around: u64 ) -> u64 {
	match entry.kind.as_str() {
		"started" => 0,
		_ if is_whole_board( entry ) => 0,
		"rolled" => 930,
		"moved" if is_carried( entry ) => 500,
		"moved" => {
			let steps = steps( entry , around );
			steps * if steps > 8 { 110 } else { 210 } + 150
		}
		"pocket_money" => 450,
		"card" => 1700,
		"paid_rent" | "well" | "finished" => 900,
		"bought" | "short" | "show" | "puddle" | "free_stall" => 800,
		_ => 650,
	}
}

/// More moves than this at once are not walked through: the page jumps to the
/// last one, as play() in static/js/table.js does.
const WALKS_MOST: u64 = 6;

/// When the page shows each line after version `shown`, by the line's number,
/// in milliseconds from now. `gone` is how long it has been showing the first
/// of those moves. It is an estimate, from the same numbers the computer's
/// pause has.
pub fn appears( state: &State , pace_ms: u32 , shown: u64 , gone: Duration ) -> HashMap<u64 , u64> {
	let around = state.park.spaces().len() as u64;
	let beat = beat_ms( u64::from( pace_ms ) );
	let gone = u64::try_from( gone.as_millis() ).unwrap_or( u64::MAX );
	let is_jump = state.version.saturating_sub( shown ) > WALKS_MOST;
	let mut at = 0;
	let mut is_whole = is_jump;
	let mut times = HashMap::new();
	for entry in state.log.iter().filter( |entry| entry.v > shown ) {
		is_whole = is_whole || is_whole_board( entry );
		let ( before , takes ) = match beat {
			_ if is_whole => ( 0 , 0 ),
			Some( beat ) => {
				let quarters = quarter_beats( entry , around );
				( seen_after( entry , quarters , 4 , 4 ) * beat / 4 , quarters * beat / 4 )
			}
			None => {
				let takes = usual_ms( entry , around );
				let percent = percent( pace_ms , state.version - entry.v + 1 );
				( seen_after( entry , takes , 510 , 150 ) * percent / 100 , takes * percent / 100 )
			}
		};
		times.insert( entry.n , ( at + before ).saturating_sub( gone ) );
		at += takes;
	}
	times
}

/// How far into a line its result can be seen: a die has to land after `lands`,
/// and a walk ends `rests` before its time is over. The rest show at once.
fn seen_after( entry: &LogEntry , takes: u64 , lands: u64 , rests: u64 ) -> u64 {
	match entry.kind.as_str() {
		"rolled" => lands,
		"moved" if !is_carried( entry ) => takes.saturating_sub( rests ),
		_ => 0,
	}
}

/// How long the page takes against the usual, in percent, as pace() and
/// speed() in static/js/table.js have it. `behind` is how many moves it has
/// left to show.
fn percent( pace_ms: u32 , behind: u64 ) -> u64 {
	let pace = match pace_ms {
		800 => 35,
		1500 => 60,
		4000 => 170,
		6000 => 260,
		_ => 100,
	};
	let hurry = match behind {
		4.. if pace > 100 => 50,
		_ if pace > 100 => 100,
		3.. => 40,
		2 => 70,
		_ => 100,
	};
	pace * hurry / 100
}

/// The table as it is now, if it is still there.
fn look( app: &App , table: &( String , String ) ) -> Result<Option<Game>> {
	let Some( scope ) = app.instances.enter( &table.0 )? else { return Ok( None ) };
	scope.store.read( |tx| Ok( games::get( tx , &table.1 ).ok() ) )
}

#[cfg( test )]
mod tests {
	use serde_json::json;

	use super::{ appears , show_ms , show_quarter_beats };
	use std::time::Duration;
	use crate::engine::{ Park , Rules , SeatInfo , State , SystemDice };

	#[test]
	fn a_move_is_shown_for_as_long_as_its_lines_take() {
		let seat = |name: &str| SeatInfo { user_id: 0 , name: name.into() , character: "snail".into() , bot: true , level: "easy".into() };
		let mut state = State::new( &mut SystemDice , &[ seat( "a" ) , seat( "b" ) ] , 100 , Park::standard() , Rules::Standard );
		state.version += 1;
		let last = state.park.spaces().len() - 1;
		state.note( Some( 0 ) , "rolled" , json!( { "die": 3 } ) );
		// Past the gate: three steps, not most of the way around.
		state.note( Some( 0 ) , "moved" , json!( { "from": last , "to": 2 } ) );
		state.note( Some( 0 ) , "bought" , json!( { "space": 2 , "amount": 1 } ) );
		state.version += 1;
		assert_eq!( show_ms( &state ) , 930 + 3 * 210 + 150 + 800 );
		assert_eq!( show_quarter_beats( &state ) , 12 + 3 * 3 + 4 + 16 + 20 );
		let times = |pace , gone| {
			let times = appears( &state , pace , state.version - 1 , Duration::from_millis( gone ) );
			let mut times: Vec<u64> = times.into_values().collect();
			times.sort_unstable();
			times
		};
		assert_eq!( times( 2500 , 0 ) , [ 510 , 930 + 630 , 930 + 780 ] , "the die lands, the walk ends, the stall is bought" );
		assert_eq!( times( 2500 , 1000 ) , [ 0 , 560 , 710 ] );
		assert_eq!( times( 25_000 , 0 ) , [ 3000 , 9000 + 6750 , 9000 + 9750 ] );
		assert!( appears( &state , 2500 , state.version , Duration::ZERO ).is_empty() );
		state.note( Some( 1 ) , "undo" , json!( {} ) );
		state.version += 1;
		assert_eq!( show_ms( &state ) , 0 , "only the last move counts, and an undo is shown at once" );
	}
}
