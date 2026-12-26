use macros::{ route , schema };

use crate::db::Tx;
use crate::errors::Result;
use crate::http::Ctx;
use crate::models::messages::{ self , Message };

/// The change topic of every table's chat in an instance.
const TOPIC: &str = "chat";

#[schema]
pub struct ListMessagesIn {
	/// The table's id, from list_games.
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
}

#[schema]
pub struct ListMessagesOut {
	/// At most the newest 500, oldest first.
	pub messages: Vec<Message>,
}

/// The chat at a table.
#[route( "GET /api/games/{id}/messages" , summary = "Read a table's chat" , tag = "Chat" , errors = [ 404 ] , mcp = "list_messages" )]
fn list_messages( c: &Ctx , input: ListMessagesIn ) -> Result<ListMessagesOut> {
	Ok( ListMessagesOut { messages: c.store()?.read( |tx| messages::list( tx , &input.id ) )? } )
}

#[schema]
pub struct MessageOut {
	pub ok: bool,
	pub message: Message,
}

fn change( c: &Ctx , work: impl FnOnce( &Tx ) -> Result<Message> ) -> Result<MessageOut> {
	let scope = c.scope()?;
	let message = scope.store.write( work )?;
	c.app.changes.publish( &scope.id , TOPIC );
	Ok( MessageOut { ok: true , message } )
}

#[schema]
pub struct SendMessageIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// 1 to 500 characters.
	#[field( max_length = 500 , error = "text must be 1 to 500 characters" )]
	pub text: String,
}

/// Say something at a table. Everyone who can see the table can read it.
#[route( "POST /api/games/{id}/messages" , summary = "Say something" , tag = "Chat" , errors = [ 404 ] , mcp = "send_message" )]
fn send_message( c: &Ctx , input: SendMessageIn ) -> Result<MessageOut> {
	let user_id = c.user_id()?;
	change( c , |tx| messages::post( tx , &input.id , user_id , &input.text ) )
}

#[schema]
pub struct EditMessageIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The message's seq.
	#[field( path )]
	pub seq: u64,
	/// 1 to 500 characters.
	#[field( max_length = 500 , error = "text must be 1 to 500 characters" )]
	pub text: String,
}

/// Change a message of your own.
#[route( "POST /api/games/{id}/messages/{seq}/edit" , summary = "Edit a message" , tag = "Chat" , errors = [ 403 , 404 ] , mcp = "edit_message" )]
fn edit_message( c: &Ctx , input: EditMessageIn ) -> Result<MessageOut> {
	let user_id = c.user_id()?;
	change( c , |tx| messages::edit( tx , &input.id , input.seq , user_id , &input.text ) )
}

#[schema]
pub struct DeleteMessageIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The message's seq.
	#[field( path )]
	pub seq: u64,
}

/// Take back a message of your own; an admin may take back anyone's. It cannot be undone.
#[route( "POST /api/games/{id}/messages/{seq}/delete" , summary = "Delete a message" , tag = "Chat" , errors = [ 403 , 404 ] , mcp = "delete_message" , destructive )]
fn delete_message( c: &Ctx , input: DeleteMessageIn ) -> Result<MessageOut> {
	let by = c.actor()?.by();
	change( c , |tx| messages::delete( tx , &input.id , input.seq , &by ) )
}
