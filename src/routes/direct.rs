use macros::{ route , schema };

use super::paging::Page;
use crate::db::Tx;
use crate::errors::Result;
use crate::http::Ctx;
use crate::models::direct::{ self , Message , Person , Summary };

/// The change topic of every conversation in an instance. It says only that
/// some conversation changed, not whose.
const TOPIC: &str = "direct";

#[schema]
pub struct ListPeopleIn {
	#[field( flatten )]
	pub page: Page,
}

#[schema]
pub struct ListPeopleOut {
	/// By name.
	pub people: Vec<Person>,
	/// Offset of the next page, or null on the last one.
	pub next: Option<u64>,
	pub total: u64,
}

/// Everyone with an account that works, yourself included, with their avatars.
#[route( "GET /api/people" , summary = "List the people here" , tag = "Messages" , mcp = "list_people" )]
fn list_people( c: &Ctx , input: ListPeopleIn ) -> Result<ListPeopleOut> {
	let cut = input.page.cut( c.store()?.read( direct::people )? );
	Ok( ListPeopleOut { people: cut.rows , next: cut.next , total: cut.total } )
}

#[schema]
pub struct ListConversationsOut {
	/// The one with the newest message first.
	pub conversations: Vec<Summary>,
	/// Unread messages in all of them.
	pub unread: u64,
}

/// Your direct messages: who with, the newest message and how many you have not read.
#[route( "GET /api/conversations" , summary = "List your conversations" , tag = "Messages" , mcp = "list_conversations" )]
fn list_conversations( c: &Ctx ) -> Result<ListConversationsOut> {
	let user_id = c.user_id()?;
	let conversations = c.store()?.read( |tx| direct::conversations( tx , user_id ) )?;
	Ok( ListConversationsOut { unread: conversations.iter().map( |row| row.unread ).sum() , conversations } )
}

#[schema]
pub struct GetConversationIn {
	/// The other person's id, from list_people.
	#[field( path , minimum = 1 , error = "invalid user id" )]
	pub user_id: u64,
	/// Only messages before this seq: the oldest one you have.
	#[field( query , minimum = 1 , error = "before must be 1 or more" )]
	pub before: Option<u64>,
	/// Messages to return. Default 50.
	#[field( query , minimum = 1 , maximum = 200 , default = 50 , error = "limit must be 1-200" )]
	pub limit: u64,
}

#[schema]
pub struct GetConversationOut {
	pub with: Person,
	/// Whether they can still be written to.
	pub can_write: bool,
	/// The newest ones, oldest first.
	pub messages: Vec<Message>,
	/// Whether there are older ones.
	pub more: bool,
	/// The newest seq you have read.
	pub read_seq: u64,
}

/// Your messages with one person. Only the two of you can read them. Reading them here does not mark
/// them read: mark_conversation_read does.
#[route( "GET /api/conversations/{user_id}" , summary = "Read a conversation" , tag = "Messages" , errors = [ 404 ] , mcp = "get_conversation" )]
fn get_conversation( c: &Ctx , input: GetConversationIn ) -> Result<GetConversationOut> {
	let me = c.user_id()?;
	let page = c.store()?.read( |tx| direct::page( tx , me , input.user_id , input.before , input.limit ) )?;
	Ok( GetConversationOut { with: page.with , can_write: page.can_write , messages: page.messages , more: page.more , read_seq: page.read_seq } )
}

#[schema]
pub struct DirectMessageOut {
	pub ok: bool,
	pub message: Message,
}

fn change<T>( c: &Ctx , work: impl FnOnce( &Tx , u64 ) -> Result<T> ) -> Result<T> {
	let me = c.user_id()?;
	let scope = c.scope()?;
	let done = scope.store.write( |tx| work( tx , me ) )?;
	c.app.changes.publish( &scope.id , TOPIC );
	Ok( done )
}

#[schema]
pub struct SendDirectMessageIn {
	/// The other person's id, from list_people.
	#[field( path , minimum = 1 , error = "invalid user id" )]
	pub user_id: u64,
	/// 1 to 2000 characters.
	#[field( max_length = 2000 , error = "text must be 1 to 2000 characters" )]
	pub text: String,
}

/// Write to one person. Only the two of you can read it.
#[route( "POST /api/conversations/{user_id}/messages" , summary = "Send a direct message" , tag = "Messages" , errors = [ 404 ] , mcp = "send_direct_message" )]
fn send_direct_message( c: &Ctx , input: SendDirectMessageIn ) -> Result<DirectMessageOut> {
	let message = change( c , |tx , me| direct::send( tx , me , input.user_id , &input.text ) )?;
	Ok( DirectMessageOut { ok: true , message } )
}

#[schema]
pub struct EditDirectMessageIn {
	/// The other person's id.
	#[field( path , minimum = 1 , error = "invalid user id" )]
	pub user_id: u64,
	/// The message's seq.
	#[field( path )]
	pub seq: u64,
	/// 1 to 2000 characters.
	#[field( max_length = 2000 , error = "text must be 1 to 2000 characters" )]
	pub text: String,
}

/// Change a message of your own.
#[route( "POST /api/conversations/{user_id}/messages/{seq}/edit" , summary = "Edit a direct message" , tag = "Messages" , errors = [ 403 , 404 ] , mcp = "edit_direct_message" )]
fn edit_direct_message( c: &Ctx , input: EditDirectMessageIn ) -> Result<DirectMessageOut> {
	let message = change( c , |tx , me| direct::edit( tx , me , input.user_id , input.seq , &input.text ) )?;
	Ok( DirectMessageOut { ok: true , message } )
}

#[schema]
pub struct DeleteDirectMessageIn {
	/// The other person's id.
	#[field( path , minimum = 1 , error = "invalid user id" )]
	pub user_id: u64,
	/// The message's seq.
	#[field( path )]
	pub seq: u64,
}

/// Take back a message of your own, for both of you. It cannot be undone.
#[route( "POST /api/conversations/{user_id}/messages/{seq}/delete" , summary = "Delete a direct message" , tag = "Messages" , errors = [ 403 , 404 ] , mcp = "delete_direct_message" , destructive )]
fn delete_direct_message( c: &Ctx , input: DeleteDirectMessageIn ) -> Result<DirectMessageOut> {
	let message = change( c , |tx , me| direct::delete( tx , me , input.user_id , input.seq ) )?;
	Ok( DirectMessageOut { ok: true , message } )
}

#[schema]
pub struct MarkConversationReadIn {
	/// The other person's id.
	#[field( path , minimum = 1 , error = "invalid user id" )]
	pub user_id: u64,
	/// The newest message you have seen.
	pub seq: u64,
}

#[schema]
pub struct MarkConversationReadOut {
	pub ok: bool,
	pub read_seq: u64,
}

/// Mark a conversation read up to a message. It never goes back.
#[route( "POST /api/conversations/{user_id}/read" , summary = "Mark a conversation read" , tag = "Messages" , errors = [ 404 ] , mcp = "mark_conversation_read" )]
fn mark_conversation_read( c: &Ctx , input: MarkConversationReadIn ) -> Result<MarkConversationReadOut> {
	let read_seq = change( c , |tx , me| direct::mark_read( tx , me , input.user_id , input.seq ) )?;
	Ok( MarkConversationReadOut { ok: true , read_seq } )
}
