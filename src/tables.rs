//! Runs the computer players: one thread at most for each table where the
//! computer has a move to make, a pause before every move so people can watch.

use std::collections::HashSet;
use std::sync::{ Arc , Mutex , Weak };
use std::time::Duration;

use crate::app::App;
use crate::errors::Result;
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
		std::thread::sleep( Duration::from_millis( u64::from( game.pace_ms ) ) );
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

/// The table as it is now, if it is still there.
fn look( app: &App , table: &( String , String ) ) -> Result<Option<Game>> {
	let Some( scope ) = app.instances.enter( &table.0 )? else { return Ok( None ) };
	scope.store.read( |tx| Ok( games::get( tx , &table.1 ).ok() ) )
}
