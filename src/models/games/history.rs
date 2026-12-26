//! Every version of a game, written with the move that made it: for looking
//! back, and for undo.

use macros::schema;
use serde::{ Deserialize , Serialize };

use crate::db::{ GAME_HISTORY , Tx };
use crate::engine::{ LogEntry , State , View , view_for };
use crate::errors::{ Result , not_found };
use crate::time::Time;

/// A version as it is stored: the state without its log, and the lines its
/// move added.
#[derive( Debug , Clone , Serialize , Deserialize )]
struct Version {
	version: u64,
	at: Time,
	log: Vec<LogEntry>,
	state: State,
}

/// One move, without the state it made.
#[schema( name = "GameStep" )]
pub struct Step {
	pub version: u64,
	pub at: Time,
	pub log: Vec<LogEntry>,
}

fn prefix( id: &str ) -> Vec<u8> {
	[ id.as_bytes() , &[ 0 ] ].concat()
}

fn key( id: &str , version: u64 ) -> Vec<u8> {
	[ prefix( id ).as_slice() , &version.to_be_bytes() ].concat()
}

/// Writes the version `state` is, with its log lines after number `seen`.
pub fn record( tx: &Tx , id: &str , state: &State , seen: u64 ) -> Result<()> {
	let mut state = state.clone();
	let log = std::mem::take( &mut state.log ).into_iter().filter( |line| line.n > seen ).collect();
	tx.put( GAME_HISTORY , key( id , state.version ) , &Version { version: state.version , at: Time::now() , log , state } )
}

pub fn state_at( tx: &Tx , id: &str , version: u64 ) -> Result<State> {
	Ok( read( tx , id , version )?.state )
}

fn read( tx: &Tx , id: &str , version: u64 ) -> Result<Version> {
	tx.get::<Version>( GAME_HISTORY , key( id , version ) )?
		.ok_or_else( || not_found( "that move is not in this game's history" ).into() )
}

/// The moves of a game, oldest first.
pub fn steps( tx: &Tx , id: &str ) -> Result<Vec<Step>> {
	let rows = tx.entries_from::<Version>( GAME_HISTORY , &prefix( id ) )?;
	Ok( rows.into_iter().map( |( _ , row )| Step { version: row.version , at: row.at , log: row.log } ).collect() )
}

/// The game as it stood at a version, seen from no seat.
pub fn view_at( tx: &Tx , id: &str , version: u64 ) -> Result<View> {
	let mut row = read( tx , id , version )?;
	row.state.log = row.log;
	Ok( view_for( &row.state , None ) )
}

pub fn forget( tx: &Tx , id: &str ) -> Result<()> {
	for ( key , _ ) in tx.entries_from::<serde::de::IgnoredAny>( GAME_HISTORY , &prefix( id ) )? {
		tx.delete( GAME_HISTORY , key )?;
	}
	Ok( () )
}
