//! Direct messages: a conversation between two accounts, which only they read.
//!
//! A conversation is keyed by both ids, the lower first, and its messages are
//! numbered from 1. A message is never removed while either account exists, only
//! emptied, so the numbers have no gaps and a page of them is read by key.

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::{ User , avatar::Avatar , users };
use crate::db::{ CONVERSATIONS , DIRECT_MESSAGES , Tx };
use crate::errors::{ Result , code , forbidden , invalid , invalid_field , not_found };
use crate::time::Time;

pub const TEXT_MAX_CHARS: usize = 2000;
/// Unread messages are counted up to this many.
const UNREAD_MAX: u64 = 100;
/// How much of the last message the list shows, in characters.
const PREVIEW_CHARS: usize = 120;

/// Someone to play with or write to.
#[schema( name = "Person" )]
pub struct Person {
	pub id: u64,
	pub display_name: String,
	/// Absent when they have not set one: their initials are shown.
	#[field( omit )]
	pub avatar: Option<Avatar>,
}

impl From<User> for Person {
	fn from( user: User ) -> Person {
		Person { id: user.id , display_name: user.display_name , avatar: user.avatar }
	}
}

#[derive( Debug , Clone , Serialize , Deserialize )]
struct Stored {
	seq: u64,
	user_id: u64,
	text: String,
	at: Time,
	edited: bool,
	deleted: bool,
}

/// One side of a conversation.
#[derive( Debug , Clone , Serialize , Deserialize )]
struct Side {
	user_id: u64,
	/// Their name when they last wrote or were written to: what is shown once
	/// the account is gone.
	name: String,
	/// The number of the newest message they have read.
	read: u64,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
struct Conversation {
	sides: [ Side; 2 ],
	last_seq: u64,
	last_at: Time,
}

#[schema( name = "DirectMessage" )]
pub struct Message {
	/// Its number in this conversation; higher is newer.
	pub seq: u64,
	/// Who wrote it.
	pub user_id: u64,
	/// Empty when it was deleted.
	pub text: String,
	pub at: Time,
	pub edited: bool,
	pub deleted: bool,
}

impl From<Stored> for Message {
	fn from( row: Stored ) -> Message {
		Message { seq: row.seq , user_id: row.user_id , text: row.text , at: row.at , edited: row.edited , deleted: row.deleted }
	}
}

/// A conversation as the list shows it.
#[schema( name = "Conversation" )]
pub struct Summary {
	/// The other person.
	pub with: Person,
	/// Whether they can still be written to.
	pub can_write: bool,
	/// Messages from them you have not read, counted up to 100.
	pub unread: u64,
	/// The start of the newest message. Empty when it was deleted.
	pub last_text: String,
	/// Whether you wrote the newest message.
	pub last_mine: bool,
	pub last_deleted: bool,
	pub last_at: Time,
}

/// Part of a conversation, oldest first.
#[derive( Debug )]
pub struct Page {
	pub with: Person,
	pub can_write: bool,
	pub messages: Vec<Message>,
	pub more: bool,
	pub read_seq: u64,
}

fn pair( a: u64 , b: u64 ) -> Vec<u8> {
	[ a.min( b ).to_be_bytes() , a.max( b ).to_be_bytes() ].concat()
}

fn key( a: u64 , b: u64 , seq: u64 ) -> Vec<u8> {
	[ pair( a , b ).as_slice() , &seq.to_be_bytes() ].concat()
}

fn no_message() -> crate::errors::Error {
	not_found( "there is no such message" ).into()
}

fn clean( text: &str ) -> Result<String> {
	let text = text.trim();
	if text.is_empty() || text.chars().count() > TEXT_MAX_CHARS {
		return Err( invalid_field( "text" , format!( "text must be 1 to {TEXT_MAX_CHARS} characters" ) ).into() );
	}
	Ok( text.to_string() )
}

/// Whether an account is someone to write to: a person whose account works.
fn is_reachable( user: &User ) -> bool {
	user.is_live() && !user.is_service()
}

impl Conversation {
	fn side( &mut self , id: u64 ) -> &mut Side {
		let at = usize::from( self.sides[ 0 ].user_id != id );
		&mut self.sides[ at ]
	}

	fn read_by( &self , id: u64 ) -> u64 {
		self.sides.iter().find( |side| side.user_id == id ).map_or( 0 , |side| side.read )
	}

	fn other( &self , id: u64 ) -> &Side {
		&self.sides[ usize::from( self.sides[ 0 ].user_id == id ) ]
	}
}

/// The person behind `id`, and whether they can be written to. An account that
/// is gone keeps the name the conversation has for it.
fn person( tx: &Tx , id: u64 , kept: Option<&Conversation> , me: u64 ) -> Result<( Person , bool )> {
	match ( users::get( tx , id )? , kept ) {
		( Some( user ) , _ ) if kept.is_some() || is_reachable( &user ) => {
			let reachable = is_reachable( &user );
			Ok( ( user.into() , reachable ) )
		}
		( None , Some( kept ) ) => {
			Ok( ( Person { id , display_name: kept.other( me ).name.clone() , avatar: None } , false ) )
		}
		_ => Err( not_found( "no such user" ).into() ),
	}
}

fn not_yourself( me: u64 , other: u64 ) -> Result<()> {
	if me == other {
		return Err( invalid( "you cannot write to yourself" ).into() );
	}
	Ok( () )
}

/// Everyone who can be written to or played with, by name.
pub fn people( tx: &Tx ) -> Result<Vec<Person>> {
	let mut people: Vec<Person> = users::list( tx )?.into_iter().filter( is_reachable ).map( Person::from ).collect();
	people.sort_by_key( |person| person.display_name.to_lowercase() );
	Ok( people )
}

fn unread( tx: &Tx , conversation: &Conversation , me: u64 , other: u64 ) -> Result<u64> {
	let mut count = 0;
	for seq in ( conversation.read_by( me ) + 1..=conversation.last_seq ).rev() {
		if tx.get::<Stored>( DIRECT_MESSAGES , key( me , other , seq ) )?.is_some_and( |row| row.user_id == other && !row.deleted ) {
			count += 1;
		}
		if count == UNREAD_MAX {
			break;
		}
	}
	Ok( count )
}

/// Your conversations, the newest first.
pub fn conversations( tx: &Tx , me: u64 ) -> Result<Vec<Summary>> {
	let mut found = Vec::new();
	for conversation in tx.list::<Conversation>( CONVERSATIONS )? {
		if !conversation.sides.iter().any( |side| side.user_id == me ) {
			continue;
		}
		let other = conversation.other( me ).user_id;
		let last = tx.get::<Stored>( DIRECT_MESSAGES , key( me , other , conversation.last_seq ) )?.ok_or_else( no_message )?;
		let ( with , can_write ) = person( tx , other , Some( &conversation ) , me )?;
		found.push( Summary {
			with,
			can_write,
			unread: unread( tx , &conversation , me , other )?,
			last_text: last.text.chars().take( PREVIEW_CHARS ).collect(),
			last_mine: last.user_id == me,
			last_deleted: last.deleted,
			last_at: conversation.last_at,
		} );
	}
	found.sort_by_key( |row| std::cmp::Reverse( row.last_at.unix_millis() ) );
	Ok( found )
}

/// The newest `limit` messages with `other`, or the ones before `before`.
/// Someone never written to has an empty conversation.
pub fn page( tx: &Tx , me: u64 , other: u64 , before: Option<u64> , limit: u64 ) -> Result<Page> {
	not_yourself( me , other )?;
	let conversation = tx.get::<Conversation>( CONVERSATIONS , pair( me , other ) )?;
	let ( with , can_write ) = person( tx , other , conversation.as_ref() , me )?;
	let last = conversation.as_ref().map_or( 0 , |conversation| conversation.last_seq );
	let end = before.map_or( last , |before| before.saturating_sub( 1 ).min( last ) );
	let start = end.saturating_sub( limit );
	let mut messages = Vec::new();
	for seq in start + 1..=end {
		messages.extend( tx.get::<Stored>( DIRECT_MESSAGES , key( me , other , seq ) )?.map( Message::from ) );
	}
	let read_seq = conversation.as_ref().map_or( 0 , |conversation| conversation.read_by( me ) );
	Ok( Page { with , can_write , messages , more: start > 0 , read_seq } )
}

pub fn send( tx: &Tx , me: u64 , other: u64 , text: &str ) -> Result<Message> {
	let text = clean( text )?;
	not_yourself( me , other )?;
	let author = users::require( tx , me )?;
	let reader = users::get( tx , other )?.filter( is_reachable ).ok_or_else( || not_found( "no such user" ) )?;
	let now = Time::now();
	let new = |user: &User| Side { user_id: user.id , name: String::new() , read: 0 };
	let mut conversation = tx
		.get::<Conversation>( CONVERSATIONS , pair( me , other ) )?
		.unwrap_or_else( || Conversation { sides: [ new( &author ) , new( &reader ) ] , last_seq: 0 , last_at: now } );
	conversation.last_seq += 1;
	conversation.last_at = now;
	let seq = conversation.last_seq;
	conversation.side( other ).name = reader.display_name;
	let side = conversation.side( me );
	// Writing back is having read what came before.
	( side.name , side.read ) = ( author.display_name , seq );
	tx.put( CONVERSATIONS , pair( me , other ) , &conversation )?;
	let row = Stored { seq , user_id: me , text , at: now , edited: false , deleted: false };
	tx.put( DIRECT_MESSAGES , key( me , other , seq ) , &row )?;
	Ok( row.into() )
}

/// Changes one of your own messages.
fn change( tx: &Tx , me: u64 , other: u64 , seq: u64 , work: impl FnOnce( &mut Stored ) ) -> Result<Message> {
	let row = tx.update::<Stored>( DIRECT_MESSAGES , key( me , other , seq ) , |row| {
		if row.deleted {
			return Err( no_message() );
		}
		if row.user_id != me {
			return Err( forbidden( code::FORBIDDEN , "you can only change your own messages" ).into() );
		}
		work( row );
		Ok( () )
	} )?;
	Ok( row.ok_or_else( no_message )?.into() )
}

pub fn edit( tx: &Tx , me: u64 , other: u64 , seq: u64 , text: &str ) -> Result<Message> {
	let text = clean( text )?;
	change( tx , me , other , seq , |row| ( row.text , row.edited ) = ( text , true ) )
}

/// Takes a message's text away for both sides.
pub fn delete( tx: &Tx , me: u64 , other: u64 , seq: u64 ) -> Result<Message> {
	change( tx , me , other , seq , |row| {
		row.text.clear();
		row.deleted = true;
	} )
}

/// Marks everything up to `seq` as read. It never goes back.
pub fn mark_read( tx: &Tx , me: u64 , other: u64 , seq: u64 ) -> Result<u64> {
	let conversation = tx.update::<Conversation>( CONVERSATIONS , pair( me , other ) , |conversation| {
		let last = conversation.last_seq;
		let side = conversation.side( me );
		side.read = side.read.max( seq.min( last ) );
		Ok( () )
	} )?;
	Ok( conversation.ok_or_else( || not_found( "there is no such conversation" ) )?.read_by( me ) )
}

/// An account is gone. The other person keeps the conversation; one whose two
/// accounts are both gone goes with the second.
pub fn account_gone( tx: &Tx , id: u64 ) -> Result<()> {
	for ( place , conversation ) in tx.entries::<Conversation>( CONVERSATIONS )? {
		if !conversation.sides.iter().any( |side| side.user_id == id ) || users::get( tx , conversation.other( id ).user_id )?.is_some() {
			continue;
		}
		for ( row , _ ) in tx.entries_from::<serde::de::IgnoredAny>( DIRECT_MESSAGES , &place )? {
			tx.delete( DIRECT_MESSAGES , row )?;
		}
		tx.delete( CONVERSATIONS , place )?;
	}
	Ok( () )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::errors::as_refusal;
	use crate::models::credentials::test_support::{ account , store };
	use crate::models::{ By , Role };

	fn status_of<T: std::fmt::Debug>( result: Result<T> ) -> u16 {
		as_refusal( &result.unwrap_err() ).expect( "a refusal" ).status
	}

	#[test]
	fn two_people_write_and_nobody_else_reads() {
		let ( _folder , store ) = store();
		let [ ann , bob , cat ] = [ "Ann" , "Bob" , "Cat" ].map( |name| account( &store , name , Role::User ).id );
		store.write( |tx| send( tx , ann , bob , " hello " ) ).unwrap();
		store.write( |tx| send( tx , ann , bob , "there" ) ).unwrap();

		let mine = store.read( |tx| conversations( tx , bob ) ).unwrap();
		assert_eq!( ( mine.len() , mine[ 0 ].unread , mine[ 0 ].with.id , mine[ 0 ].last_mine ) , ( 1 , 2 , ann , false ) );
		assert_eq!( store.read( |tx| conversations( tx , ann ) ).unwrap()[ 0 ].unread , 0 );
		assert!( store.read( |tx| conversations( tx , cat ) ).unwrap().is_empty() );
		assert!( store.read( |tx| page( tx , cat , ann , None , 50 ) ).unwrap().messages.is_empty() );

		assert_eq!( store.write( |tx| mark_read( tx , bob , ann , 99 ) ).unwrap() , 2 );
		assert_eq!( store.write( |tx| mark_read( tx , bob , ann , 1 ) ).unwrap() , 2 );
		assert_eq!( store.read( |tx| conversations( tx , bob ) ).unwrap()[ 0 ].unread , 0 );
		assert_eq!( status_of( store.write( |tx| mark_read( tx , cat , ann , 1 ) ) ) , 404 );
	}

	#[test]
	fn only_the_author_changes_a_message() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let bob = account( &store , "Bob" , Role::Admin ).id;
		store.write( |tx| send( tx , ann , bob , "hello" ) ).unwrap();
		assert_eq!( status_of( store.write( |tx| edit( tx , bob , ann , 1 , "no" ) ) ) , 403 );
		assert_eq!( status_of( store.write( |tx| delete( tx , bob , ann , 1 ) ) ) , 403 );
		assert!( store.write( |tx| edit( tx , ann , bob , 1 , "hi" ) ).unwrap().edited );
		assert_eq!( store.write( |tx| delete( tx , ann , bob , 1 ) ).unwrap().text , "" );
		assert_eq!( status_of( store.write( |tx| edit( tx , ann , bob , 1 , "again" ) ) ) , 404 );
		let row = store.read( |tx| conversations( tx , bob ) ).unwrap().remove( 0 );
		assert_eq!( ( row.unread , row.last_deleted ) , ( 0 , true ) );
	}

	#[test]
	fn who_and_what_can_be_written() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let bob = account( &store , "Bob" , Role::User ).id;
		assert_eq!( status_of( store.write( |tx| send( tx , ann , ann , "me" ) ) ) , 400 );
		assert_eq!( status_of( store.write( |tx| send( tx , ann , 99 , "who" ) ) ) , 404 );
		assert_eq!( status_of( store.write( |tx| send( tx , ann , bob , "  " ) ) ) , 400 );
		assert_eq!( status_of( store.write( |tx| send( tx , ann , bob , &"x".repeat( TEXT_MAX_CHARS + 1 ) ) ) ) , 400 );
		assert_eq!( status_of( store.read( |tx| page( tx , ann , 99 , None , 50 ) ) ) , 404 );
		store.write( |tx| users::set_disabled( tx , &By::Operator , bob , true ) ).unwrap();
		assert_eq!( status_of( store.write( |tx| send( tx , ann , bob , "hello" ) ) ) , 404 );
		assert_eq!( store.read( people ).unwrap().len() , 1 );
	}

	#[test]
	fn a_long_conversation_comes_a_page_at_a_time() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let bob = account( &store , "Bob" , Role::User ).id;
		for n in 1..=5 {
			store.write( |tx| send( tx , ann , bob , &n.to_string() ) ).unwrap();
		}
		let seqs = |before , limit| {
			let page = store.read( |tx| page( tx , bob , ann , before , limit ) ).unwrap();
			( page.messages.iter().map( |message| message.seq ).collect::<Vec<_>>() , page.more )
		};
		assert_eq!( seqs( None , 2 ) , ( vec![ 4 , 5 ] , true ) );
		assert_eq!( seqs( Some( 4 ) , 2 ) , ( vec![ 2 , 3 ] , true ) );
		assert_eq!( seqs( Some( 2 ) , 2 ) , ( vec![ 1 ] , false ) );
	}

	#[test]
	fn a_conversation_goes_with_its_second_account() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let bob = account( &store , "Bob" , Role::User ).id;
		store.write( |tx| send( tx , ann , bob , "hello" ) ).unwrap();
		store.write( |tx| users::delete( tx , &By::Operator , ann ) ).unwrap();
		let row = store.read( |tx| conversations( tx , bob ) ).unwrap().remove( 0 );
		assert_eq!( ( row.with.display_name.as_str() , row.can_write ) , ( "Ann" , false ) );
		assert_eq!( store.read( |tx| page( tx , bob , ann , None , 50 ) ).unwrap().messages.len() , 1 );
		store.write( |tx| users::delete( tx , &By::Operator , bob ) ).unwrap();
		assert!( store.read( |tx| tx.list::<serde_json::Value>( DIRECT_MESSAGES ) ).unwrap().is_empty() );
		assert!( store.read( |tx| tx.list::<serde_json::Value>( CONVERSATIONS ) ).unwrap().is_empty() );
	}
}
