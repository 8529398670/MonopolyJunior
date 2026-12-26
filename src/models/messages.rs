//! The chat at a table.

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::{ By , Role , games , users };
use crate::db::{ MESSAGES , Tx };
use crate::errors::{ Result , code , forbidden , invalid_field , not_found };
use crate::time::Time;

pub const TEXT_MAX_CHARS: usize = 500;
/// The newest messages a table keeps.
const KEEP: usize = 500;

#[derive( Debug , Clone , Serialize , Deserialize )]
struct Stored {
	seq: u64,
	user_id: u64,
	name: String,
	text: String,
	at: Time,
	edited: bool,
	deleted: bool,
}

#[schema( name = "GameMessage" )]
pub struct Message {
	/// Its number at this table; higher is newer.
	pub seq: u64,
	pub user_id: u64,
	pub name: String,
	/// Empty when it was deleted.
	pub text: String,
	pub at: Time,
	pub edited: bool,
	pub deleted: bool,
}

impl From<Stored> for Message {
	fn from( row: Stored ) -> Message {
		Message {
			seq: row.seq,
			user_id: row.user_id,
			name: row.name,
			text: row.text,
			at: row.at,
			edited: row.edited,
			deleted: row.deleted,
		}
	}
}

fn prefix( game_id: &str ) -> Vec<u8> {
	[ game_id.as_bytes() , &[ 0 ] ].concat()
}

fn key( game_id: &str , seq: u64 ) -> Vec<u8> {
	[ prefix( game_id ).as_slice() , &seq.to_be_bytes() ].concat()
}

fn clean( text: &str ) -> Result<String> {
	let text = text.trim();
	if text.is_empty() || text.chars().count() > TEXT_MAX_CHARS {
		return Err( invalid_field( "text" , format!( "text must be 1 to {TEXT_MAX_CHARS} characters" ) ).into() );
	}
	Ok( text.to_string() )
}

fn rows( tx: &Tx , game_id: &str ) -> Result<Vec<Stored>> {
	let rows = tx.entries_from::<Stored>( MESSAGES , &prefix( game_id ) )?;
	Ok( rows.into_iter().map( |( _ , row )| row ).collect() )
}

/// The table's messages, oldest first.
pub fn list( tx: &Tx , game_id: &str ) -> Result<Vec<Message>> {
	games::get( tx , game_id )?;
	Ok( rows( tx , game_id )?.into_iter().map( Message::from ).collect() )
}

pub fn post( tx: &Tx , game_id: &str , user_id: u64 , text: &str ) -> Result<Message> {
	let text = clean( text )?;
	games::get( tx , game_id )?;
	let name = users::require( tx , user_id )?.display_name;
	let earlier = rows( tx , game_id )?;
	let seq = earlier.last().map_or( 0 , |row| row.seq ) + 1;
	for old in earlier.iter().take( ( earlier.len() + 1 ).saturating_sub( KEEP ) ) {
		tx.delete( MESSAGES , key( game_id , old.seq ) )?;
	}
	let row = Stored { seq , user_id , name , text , at: Time::now() , edited: false , deleted: false };
	tx.put( MESSAGES , key( game_id , seq ) , &row )?;
	Ok( row.into() )
}

fn change( tx: &Tx , game_id: &str , seq: u64 , work: impl FnOnce( &mut Stored ) -> Result<()> ) -> Result<Message> {
	games::get( tx , game_id )?;
	let row = tx.update::<Stored>( MESSAGES , key( game_id , seq ) , |row| {
		if row.deleted {
			return Err( not_found( "there is no such message" ).into() );
		}
		work( row )
	} )?;
	Ok( row.ok_or_else( || not_found( "there is no such message" ) )?.into() )
}

pub fn edit( tx: &Tx , game_id: &str , seq: u64 , user_id: u64 , text: &str ) -> Result<Message> {
	let text = clean( text )?;
	change( tx , game_id , seq , |row| {
		if row.user_id != user_id {
			return Err( forbidden( code::FORBIDDEN , "you can only edit your own messages" ).into() );
		}
		( row.text , row.edited ) = ( text , true );
		Ok( () )
	} )
}

/// Takes a message's text away: its author's to do, or an admin's.
pub fn delete( tx: &Tx , game_id: &str , seq: u64 , by: &By ) -> Result<Message> {
	let is_admin = users::get( tx , by.id() )?.is_some_and( |user| user.role >= Role::Admin );
	change( tx , game_id , seq , |row| {
		if row.user_id != by.id() && !is_admin {
			return Err( forbidden( code::FORBIDDEN , "you can only delete your own messages" ).into() );
		}
		row.text.clear();
		row.deleted = true;
		Ok( () )
	} )
}

pub fn forget( tx: &Tx , game_id: &str ) -> Result<()> {
	for row in rows( tx , game_id )? {
		tx.delete( MESSAGES , key( game_id , row.seq ) )?;
	}
	Ok( () )
}
