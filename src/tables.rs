//! Runs the computer players: one thread at most for each table where the
//! computer has a move to make, a pause before every move so people can watch.

use std::collections::HashSet;
use std::sync::{ Arc , Mutex , Weak };
use std::time::Duration;

use crate::app::App;
use crate::errors::Result;
use crate::engine::{ LogEntry , Phase , State };
use crate::models::games::{ self , Game };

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
	let of = |entry: &LogEntry| match entry.kind.as_str() {
		"started" | "undo" | "redo" | "back" | "late" | "restarted" => 0,
		"rolled" | "pocket_money" => 12,
		"moved" if entry.args[ "carried" ].as_bool() == Some( true ) => 12,
		"moved" => steps( entry , around ).min( 8 ) * 3 + 4,
		"card" => 20,
		"paid_rent" | "well" | "bought" | "short" | "show" | "puddle" | "free_stall" => 16,
		_ => 4,
	};
	let lines: u64 = state.log.iter().filter( |entry| entry.v == state.version ).map( of ).sum();
	// Then the round, the side panel, whose turn it is, and their two marks. A
	// turn that waits for a choice goes on: the side panel, Roll and the status.
	match ( lines , state.phase ) {
		( 0 , _ ) => 0,
		( _ , Phase::Choose | Phase::Buy ) => lines + 12,
		_ => lines + 20,
	}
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
	let of = |entry: &LogEntry| match entry.kind.as_str() {
		// These put a whole board back at once.
		"started" | "undo" | "redo" | "back" | "late" | "restarted" => 0,
		"rolled" => 930,
		"moved" if entry.args[ "carried" ].as_bool() == Some( true ) => 500,
		"moved" => {
			let steps = steps( entry , around );
			steps * if steps > 8 { 110 } else { 210 } + 150
		}
		"pocket_money" => 450,
		"card" => 1700,
		"paid_rent" | "well" | "finished" => 900,
		"bought" | "short" | "show" | "puddle" | "free_stall" => 800,
		_ => 650,
	};
	state.log.iter().filter( |entry| entry.v == state.version ).map( of ).sum()
}

/// The table as it is now, if it is still there.
fn look( app: &App , table: &( String , String ) ) -> Result<Option<Game>> {
	let Some( scope ) = app.instances.enter( &table.0 )? else { return Ok( None ) };
	scope.store.read( |tx| Ok( games::get( tx , &table.1 ).ok() ) )
}

#[cfg( test )]
mod tests {
	use serde_json::json;

	use super::{ show_ms , show_quarter_beats };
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
		state.note( Some( 1 ) , "undo" , json!( {} ) );
		state.version += 1;
		assert_eq!( show_ms( &state ) , 0 , "only the last move counts, and an undo is shown at once" );
	}
}
