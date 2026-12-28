//! Agent Instructions: what an account tells the voice agents that play for it.

use macros::{ route , schema };
use serde_json::json;

use crate::errors::{ Refusal , Result , code , forbidden , invalid_field , not_found };
use crate::http::Ctx;
use crate::logs::Kind;
use crate::models::agent::{ self , AgentSettings , May , Notes , Own , OwnNotes };
use crate::models::api_keys;
use crate::models::voice::{ self , style::{ Change , PlayerType } };

/// How to play with somebody who answers yes or no: the same for every player.
pub( super ) const GUIDE: &str = include_str!( "../../static/voice-agent.md" );

#[schema]
pub struct AgentOut {
	pub ok: bool,
	/// Goes up with every change. get_questions has it too: when it differs there, read these again.
	pub instructions_version: u64,
	/// How to play with the player. It is the same for everyone, and the notes never change its rules.
	pub guide: String,
	/// What this player's helpers wrote about them.
	pub notes: Notes,
	/// Your own notes, which no other agent gets. A person signed in has none.
	#[field( omit )]
	pub own_notes: Option<OwnNotes>,
	pub may: May,
}

fn out( settings: AgentSettings , own: Option<Own> ) -> AgentOut {
	let instructions_version = version_of( &settings , own.as_ref() );
	AgentOut { ok: true , instructions_version , guide: GUIDE.into() , notes: settings.notes , own_notes: own.map( |own| own.notes ) , may: settings.may }
}

/// What the agent that asks has set for itself: None for a person signed in.
pub( super ) fn own_of( c: &Ctx ) -> Result<Option<Own>> {
	Ok( c.actor()?.key().map( |key| key.own.clone() ) )
}

/// The key whose own settings a change is for: None when it is for everyone.
/// A person's change always is.
pub( super ) fn only_for( c: &Ctx , for_everyone: bool ) -> Result<Option<String>> {
	Ok( c.actor()?.key().filter( |_| !for_everyone ).map( |key| key.id.clone() ) )
}

/// Both only go up, so their sum changes whenever one of them does.
pub( super ) fn version_of( settings: &AgentSettings , own: Option<&Own> ) -> u64 {
	settings.version + own.map_or( 0 , |own| own.version )
}

pub( super ) fn is_shared( field: &str ) -> Refusal {
	invalid_field( field , format!( "{field} is the same for every agent: ask the helper whether to change it for everyone, and send for_everyone true only if they say so" ) )
}

/// How to play for the player whose account this is: the guide, the notes about them, and what you may
/// do. Read it before anything else, and follow it.
#[route( "GET /api/voice/agent" , summary = "Get the agent instructions" , tag = "Yes or no play" , mcp = "get_agent_instructions" , mcp_play )]
fn get_agent( c: &Ctx ) -> Result<AgentOut> {
	Ok( out( c.actor()?.user.agent.clone() , own_of( c )? ) )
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
	/// What to do in quiet moments, while the player does not answer.
	#[field( omit , max_length = 1000 , error = "quiet must be at most 1000 characters" )]
	pub quiet: Option<String>,
	/// Whether an agent may change the pace and the yes or no settings.
	#[field( omit )]
	pub may_pace: Option<bool>,
	/// Whether an agent may switch between the modes as it goes.
	#[field( omit )]
	pub may_modes: Option<bool>,
	/// Whether an agent may write the notes with save_notes.
	#[field( omit )]
	pub may_notes: Option<bool>,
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
/// may write the notes with save_notes, and never changes what it may do.
#[route(
	"POST /api/voice/agent",
	summary = "Change the agent instructions",
	tag = "Yes or no play",
	access = SESSION_ONLY,
	mcp_http = "An agent does not change what it may do. save_notes writes the notes.",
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
				( &mut notes.quiet , &input.quiet ),
			] {
				if let Some( sent ) = sent {
					*note = sent.trim().to_string();
				}
			}
			for ( switch , sent ) in [
				( &mut may.pace , input.may_pace ),
				( &mut may.modes , input.may_modes ),
				( &mut may.notes , input.may_notes ),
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
	Ok( out( settings , None ) )
}

#[schema]
pub struct SaveNotesIn {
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
	/// What to do in quiet moments, while the player does not answer.
	#[field( omit , max_length = 1000 , error = "quiet must be at most 1000 characters" )]
	pub quiet: Option<String>,
	/// true puts the text in place of the note. Otherwise it goes on a new line under what is there.
	#[field( default = false )]
	pub replace: bool,
	/// true changes it for every agent and for the game itself, and only when a helper has said that it is
	/// for everyone. Otherwise it is only yours. A person signed in always changes it for everyone.
	#[field( default = false )]
	pub for_everyone: bool,
}

#[schema]
pub struct NotesOut {
	pub ok: bool,
	pub instructions_version: u64,
	/// The notes for everyone.
	pub notes: Notes,
	/// Your own notes, which no other agent gets.
	#[field( omit )]
	pub own_notes: Option<OwnNotes>,
}

/// A note with a line added to it, unless it is there already.
fn with_line( now: &str , line: &str ) -> String {
	if now.is_empty() {
		return line.to_string();
	}
	if line.is_empty() || now.lines().any( |had| had.trim() == line ) { now.to_string() } else { format!( "{now}\n{line}" ) }
}

/// Write a note for the next time. Without for_everyone it is your own, which no other agent gets: talk,
/// cheer and other. The notes for everyone also say what means yes and no, what to avoid,
/// and what to do in quiet moments. What is left out stays.
#[route(
	"POST /api/voice/notes",
	summary = "Save notes about the player",
	tag = "Yes or no play",
	mcp = "save_notes",
	mcp_play,
	mcp_note = "Only what an assistant tells you, or what they agree to when you ask them. for_everyone only when they say that it is for everyone. A note is one short line, and is added to what is there unless replace is true.",
)]
fn save_notes( c: &Ctx , input: SaveNotesIn ) -> Result<NotesOut> {
	let user_id = c.user_id()?;
	let key = only_for( c , input.for_everyone )?;
	let ( settings , own ) = c.store()?.write( |tx| {
		let mut too_long = None;
		let mut write = |field: &'static str , note: &mut String , sent: &Option<String> , most: usize| {
			let Some( sent ) = sent.as_deref().map( str::trim ) else { return };
			let text = if input.replace { sent.to_string() } else { with_line( note , sent ) };
			if text.chars().count() > most {
				too_long = Some( ( field , most ) );
			}
			*note = text;
		};
		let ( mut settings , mut own ) = ( c.actor()?.user.agent.clone() , own_of( c )? );
		if let Some( key ) = &key {
			let shared = [ ( "means_yes" , &input.means_yes ) , ( "means_no" , &input.means_no ) , ( "avoid" , &input.avoid ) , ( "quiet" , &input.quiet ) ];
			if let Some( ( field , _ ) ) = shared.into_iter().find( |( _ , sent )| sent.is_some() ) {
				return Err( is_shared( field ).into() );
			}
			own = Some( agent::change_own( tx , key , |own| {
				write( "talk" , &mut own.notes.talk , &input.talk , 500 );
				write( "cheer" , &mut own.notes.cheer , &input.cheer , 500 );
				write( "other" , &mut own.notes.other , &input.other , 2000 );
			} )? );
		} else {
			settings = agent::change( tx , user_id , |agent| {
				let notes = &mut agent.notes;
				write( "means_yes" , &mut notes.means_yes , &input.means_yes , 500 );
				write( "means_no" , &mut notes.means_no , &input.means_no , 500 );
				write( "talk" , &mut notes.talk , &input.talk , 500 );
				write( "cheer" , &mut notes.cheer , &input.cheer , 500 );
				write( "avoid" , &mut notes.avoid , &input.avoid , 500 );
				write( "other" , &mut notes.other , &input.other , 2000 );
				write( "quiet" , &mut notes.quiet , &input.quiet , 1000 );
			} )?;
		}
		// An error undoes all of it.
		match too_long {
			Some( ( field , most ) ) => {
				Err( invalid_field( field , format!( "{field} would be over {most} characters: send the whole note, shorter, with replace true" ) ).into() )
			}
			None => Ok( ( settings , own ) ),
		}
	} )?;
	c.app.changes.publish( &c.scope()?.id , super::voice::TOPIC );
	let version = version_of( &settings , own.as_ref() );
	c.audit( Kind::Ui , "saved notes for the agents" , json!( { "version": version , "for_everyone": key.is_none() } ) );
	Ok( NotesOut { ok: true , instructions_version: version , notes: settings.notes , own_notes: own.map( |own| own.notes ) } )
}

/// What one agent has set for itself.
#[schema( name = "AgentOwn" )]
pub struct AgentOwn {
	pub key_id: String,
	/// The name of its API key.
	pub name: String,
	pub notes: OwnNotes,
	/// Its tone, where it is not the one for everyone.
	pub style: Change,
	/// Whether it also has a tone for one table only.
	pub only_one_game: bool,
}

#[schema]
pub struct AgentsOut {
	pub ok: bool,
	pub agents: Vec<AgentOwn>,
}

/// The agents that have settings of their own: one for each API key. The others follow the settings for
/// everyone.
#[route(
	"GET /api/voice/agents",
	summary = "List the agents' own settings",
	tag = "Yes or no play",
	access = SESSION_ONLY,
	mcp_http = "For the player's helpers. An agent sees its own in get_agent_instructions.",
)]
fn list_agents( c: &Ctx ) -> Result<AgentsOut> {
	let user_id = c.user_id()?;
	let keys = c.store()?.read( |tx| api_keys::list_for_user( tx , user_id ) )?;
	let agents = keys.into_iter().filter( |key| !key.is_dead() && !key.own.is_empty() ).map( |key| AgentOwn {
		key_id: key.id,
		name: key.name,
		notes: key.own.notes,
		style: key.own.style,
		only_one_game: key.own.game_style.is_some(),
	} );
	Ok( AgentsOut { ok: true , agents: agents.collect() } )
}

#[schema]
pub struct ResetAgentIn {
	/// The API key of the agent. An agent leaves it out: it can only reset its own.
	#[field( omit )]
	pub key_id: Option<String>,
}

#[schema]
pub struct ResetAgentOut {
	pub ok: bool,
}

/// Let go of everything an agent has set for itself, so that it follows the settings for everyone again.
#[route(
	"POST /api/voice/agents/reset",
	summary = "Reset an agent's own settings",
	tag = "Yes or no play",
	errors = [ 403 , 404 ],
	mcp = "reset_my_settings",
	mcp_play,
	mcp_note = "Only when a helper asks for it. It clears your own notes and tone, and nothing of any other agent.",
)]
fn reset_agent( c: &Ctx , input: ResetAgentIn ) -> Result<ResetAgentOut> {
	let user_id = c.user_id()?;
	let mine = only_for( c , false )?;
	let key_id = match ( mine , input.key_id ) {
		( Some( mine ) , Some( other ) ) if mine != other => {
			return Err( forbidden( code::FORBIDDEN , "an agent can only reset its own settings" ).into() );
		}
		( Some( mine ) , _ ) => mine,
		( None , Some( key_id ) ) => key_id,
		( None , None ) => return Err( invalid_field( "key_id" , "key_id says which agent to reset" ).into() ),
	};
	c.store()?.write( |tx| {
		api_keys::get( tx , &key_id )?.filter( |key| key.user_id == user_id ).ok_or_else( || not_found( "no such API key" ) )?;
		agent::reset_own( tx , &key_id )
	} )?;
	c.app.changes.publish( &c.scope()?.id , super::voice::TOPIC );
	c.audit( Kind::Ui , "reset an agent's own settings" , json!( { "key_id": key_id } ) );
	Ok( ResetAgentOut { ok: true } )
}

/// The text an agent is given before it ever connects. Line one is its version.
const STARTER: &str = include_str!( "../../static/starter.md" );

/// Goes up when the starter text changes, so an agent can say that there is a newer one.
pub( super ) fn starter_version() -> u32 {
	STARTER.lines().next().and_then( |line| line.strip_prefix( "version " ) ).and_then( |number| number.trim().parse().ok() ).unwrap_or( 0 )
}

/// One part of the starter text for one kind of player. A line that starts
/// with @clear, @repeats or @sounds (or several, with commas) is for them only.
fn starter_part( heading: &str , player: PlayerType , fill: &[ ( &str , &str ) ] ) -> String {
	let mut lines: Vec<&str> = Vec::new();
	let mut is_here = false;
	for line in STARTER.lines().skip( 1 ) {
		if line.starts_with( "# " ) {
			is_here = line[ 2.. ].trim() == heading;
		}
		if !is_here {
			continue;
		}
		match line.strip_prefix( '@' ).and_then( |rest| rest.split_once( ' ' ) ) {
			Some( ( kinds , text ) ) if kinds.split( ',' ).any( |kind| kind == player.as_str() ) => lines.push( text ),
			Some( _ ) => {}
			None => lines.push( line ),
		}
	}
	crate::language::fill( lines.join( "\n" ).trim() , fill )
}

#[schema]
pub struct StarterIn {
	/// How the player answers: clear, repeats or sounds. Left out: as your settings have it.
	#[field( query )]
	pub player: Option<PlayerType>,
}

#[schema]
pub struct StarterOut {
	pub ok: bool,
	/// Goes up when the game has a newer text. It is also in the text.
	pub version: u32,
	pub player: PlayerType,
	/// The whole text, to paste into an agent's own instructions.
	pub text: String,
	/// How to speak and listen: the part that holds for every game.
	pub speak: String,
	/// The part that is only for Monopoly Junior.
	pub game: String,
}

/// The text to paste once into an agent's own instructions, with the player's name and their yes and no
/// filled in.
#[route(
	"GET /api/voice/starter",
	summary = "Get the starter instructions",
	tag = "Yes or no play",
	mcp = "get_starter_instructions",
	mcp_play,
	mcp_note = "For the player's assistant, who pastes it into your instructions. You need not read it out.",
)]
fn get_starter( c: &Ctx , input: StarterIn ) -> Result<StarterOut> {
	let user_id = c.user_id()?;
	let style = c.store()?.read( |tx| voice::settings( tx , user_id ) )?.style_kept();
	let actor = c.actor()?;
	let player = input.player.unwrap_or( style.player );
	let one_line = |text: &str , usual: &str| if text.is_empty() { usual.to_string() } else { text.lines().collect::<Vec<_>>().join( "; " ) };
	let notes = &actor.user.agent.notes;
	let names = style.names( &actor.user.display_name );
	let name = names[ 0 ].clone();
	let names = names.join( ", " );
	let ( yes , no , version ) = ( one_line( &notes.means_yes , "ask the helper" ) , one_line( &notes.means_no , "ask the helper" ) , starter_version().to_string() );
	let fill = [ ( "name" , name.as_str() ) , ( "names" , names.as_str() ) , ( "yes" , yes.as_str() ) , ( "no" , no.as_str() ) , ( "version" , version.as_str() ) ];
	let speak = starter_part( "How to speak and listen" , player , &fill );
	let game = starter_part( "Only for Monopoly Junior" , player , &fill );
	Ok( StarterOut { ok: true , version: starter_version() , player , text: format!( "{speak}\n\n{game}\n" ) , speak , game } )
}

#[cfg( test )]
mod tests {
	use super::*;

	#[test]
	fn each_kind_of_player_has_its_own_starter_text() {
		assert!( starter_version() > 0 );
		let fill = [ ( "name" , "Bee" ) , ( "names" , "Bee, Bumble" ) , ( "yes" , "mm" ) , ( "no" , "uh" ) , ( "version" , "1" ) ];
		let of = |player| [ "How to speak and listen" , "Only for Monopoly Junior" ].map( |part| starter_part( part , player , &fill ) ).join( "\n" );
		for player in PlayerType::ALL {
			let text = of( *player );
			assert!( text.contains( "Bee" ) && !text.contains( [ '{' , '@' ] ) , "{player}: {text}" );
			assert_eq!( text.contains( "is not an answer to a roll" ) , *player == PlayerType::Repeats , "{player}" );
		}
	}

	#[test]
	fn an_answer_is_never_asked_for_again() {
		assert!( GUIDE.contains( "an answer counts the first time" ) );
		let text = [ GUIDE , STARTER ].join( "\n" ).replace( "\n  " , " " );
		for old in [ "do not trust one word" , "same answer again." , "same one again" , "Ask again, or ask the helper" , "never an answer to a roll" , "Keep asking until they say yes" ] {
			let said = text.replace( "Do not ask for the same answer again." , "" );
			assert!( !said.contains( old ) , "{old}" );
		}
	}

	#[test]
	fn a_note_grows_by_lines() {
		assert_eq!( with_line( "" , "mm" ) , "mm" );
		assert_eq!( with_line( "mm" , "buh" ) , "mm\nbuh" );
		assert_eq!( with_line( "mm\nbuh" , "mm" ) , "mm\nbuh" );
	}
}
