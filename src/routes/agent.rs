//! Agent Instructions: what an account tells the voice agents that play for it.

use macros::{ route , schema };
use serde_json::json;

use crate::errors::Result;
use crate::http::Ctx;
use crate::logs::Kind;
use crate::models::agent::{ self , AgentSettings , May , Notes };

/// How to play with somebody who answers yes or no: the same for every player.
const GUIDE: &str = include_str!( "../../static/voice-agent.md" );

#[schema]
pub struct AgentOut {
	pub ok: bool,
	/// Goes up with every change. get_questions has it too: when it differs there, read these again.
	pub instructions_version: u64,
	/// How to play with the player. It is the same for everyone, and the notes never change its rules.
	pub guide: String,
	/// What this player's helpers wrote about them.
	pub notes: Notes,
	pub may: May,
}

fn out( settings: AgentSettings ) -> AgentOut {
	AgentOut { ok: true , instructions_version: settings.version , guide: GUIDE.into() , notes: settings.notes , may: settings.may }
}

/// How to play for the player whose account this is: the guide, the notes about them, and what you may
/// do. Read it before anything else, and follow it.
#[route( "GET /api/voice/agent" , summary = "Get the agent instructions" , tag = "Yes or no play" , mcp = "get_agent_instructions" )]
fn get_agent( c: &Ctx ) -> Result<AgentOut> {
	Ok( out( c.actor()?.user.agent.clone() ) )
}

#[schema]
pub struct SetAgentIn {
	/// The sounds, words or signs that mean yes.
	#[field( omit , max_length = 500 , error = "means_yes must be at most 500 characters" )]
	pub means_yes: Option<String>,
	/// The sounds, words or signs that mean no.
	#[field( omit , max_length = 500 , error = "means_no must be at most 500 characters" )]
	pub means_no: Option<String>,
	/// What to call the player, and how to talk to them.
	#[field( omit , max_length = 500 , error = "talk must be at most 500 characters" )]
	pub talk: Option<String>,
	/// What cheers the player on.
	#[field( omit , max_length = 500 , error = "cheer must be at most 500 characters" )]
	pub cheer: Option<String>,
	/// What to avoid.
	#[field( omit , max_length = 500 , error = "avoid must be at most 500 characters" )]
	pub avoid: Option<String>,
	/// Anything else.
	#[field( omit , max_length = 2000 , error = "other must be at most 2000 characters" )]
	pub other: Option<String>,
	/// Whether an agent may change the pace and the yes or no settings.
	#[field( omit )]
	pub may_pace: Option<bool>,
	/// Whether an agent may switch between the modes as it goes.
	#[field( omit )]
	pub may_modes: Option<bool>,
	/// Whether an agent may pause the game and go on.
	#[field( omit )]
	pub may_pause: Option<bool>,
	/// Whether an agent may undo and redo moves.
	#[field( omit )]
	pub may_undo: Option<bool>,
	/// Whether an agent may move without a yes or no question.
	#[field( omit )]
	pub may_moves: Option<bool>,
	/// Whether an agent may open, start, end and change tables.
	#[field( omit )]
	pub may_tables: Option<bool>,
	/// Whether an agent may send, edit and delete messages.
	#[field( omit )]
	pub may_chat: Option<bool>,
}

/// Change the notes and the switches; what is left out stays. Only a person signed in can: an agent
/// cannot change its own instructions.
#[route(
	"POST /api/voice/agent",
	summary = "Change the agent instructions",
	tag = "Yes or no play",
	access = SESSION_ONLY,
	mcp_http = "An agent does not change its own instructions.",
)]
fn set_agent( c: &Ctx , input: SetAgentIn ) -> Result<AgentOut> {
	let user_id = c.user_id()?;
	let settings = c.store()?.write( |tx| {
		agent::change( tx , user_id , |agent| {
			let ( notes , may ) = ( &mut agent.notes , &mut agent.may );
			for ( note , sent ) in [
				( &mut notes.means_yes , &input.means_yes ),
				( &mut notes.means_no , &input.means_no ),
				( &mut notes.talk , &input.talk ),
				( &mut notes.cheer , &input.cheer ),
				( &mut notes.avoid , &input.avoid ),
				( &mut notes.other , &input.other ),
			] {
				if let Some( sent ) = sent {
					*note = sent.trim().to_string();
				}
			}
			for ( switch , sent ) in [
				( &mut may.pace , input.may_pace ),
				( &mut may.modes , input.may_modes ),
				( &mut may.pause , input.may_pause ),
				( &mut may.undo , input.may_undo ),
				( &mut may.moves , input.may_moves ),
				( &mut may.tables , input.may_tables ),
				( &mut may.chat , input.may_chat ),
			] {
				*switch = sent.unwrap_or( *switch );
			}
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , super::voice::TOPIC );
	// The notes are about a person: the log says only that they changed.
	c.audit( Kind::Ui , "changed the agent instructions" , json!( { "version": settings.version , "may": settings.may } ) );
	Ok( out( settings ) )
}
