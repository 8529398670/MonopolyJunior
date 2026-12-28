//! Live voice calls: their settings, the providers' keys, starting one, and the
//! clips in which an answer may be hidden.

use axum::http::header;
use macros::{ route , schema };
use serde_json::json;

use super::voice::{ TOPIC , open_question };
use crate::errors::{ Result , conflict , invalid };
use crate::http::{ Ctx , Response };
use crate::logs::Kind;
use crate::models::calls::providers::{ self , About , Hosts };
use crate::models::calls::voices::{ self , GeminiVoice , OpenAiVoice , Voice };
use crate::models::calls::{ self , Clip , Filter , Provider , Score , Settings , Verdict };
use crate::models::voice::style::{ Narration , Style };
use crate::models::{ games , voice };
use crate::models::agent::Notes;
use crate::time::Time;

/// What the voice of a call is told, the same for every player.
const GUIDE: &str = include_str!( "../../static/call-agent.md" );
/// An offer is a few kilobytes of text.
const OFFER_MAX: usize = 100_000;
/// What the voice is told when somebody only wants to hear it.
const SAMPLE_GUIDE: &str = "Somebody is trying out your voice. Say the line you are sent once, word for word. Then stay quiet: say nothing more and answer nothing.";

/// Which providers have a key. The keys themselves are never sent anywhere but to their provider.
#[schema( name = "CallReady" )]
pub struct Ready {
	pub openai: bool,
	pub gemini: bool,
}

#[schema]
pub struct CallsOut {
	pub ok: bool,
	pub ready: Ready,
	/// Whether you may set the keys: only the owner.
	pub may_set_keys: bool,
	pub provider: Provider,
	pub filter: Filter,
	/// Whether clips are kept for a helper to mark. Unmarked ones go after 30 days.
	pub keep_clips: bool,
	/// A call ends by itself after this long.
	pub max_minutes: u32,
	pub openai: OpenAiVoice,
	pub gemini: GeminiVoice,
}

fn ready( c: &Ctx ) -> Result<Ready> {
	Ok( Ready { openai: key_for( c , Provider::OpenAi )?.is_some() , gemini: key_for( c , Provider::Gemini )?.is_some() } )
}

/// The key in config.yaml, which every instance uses, or this instance's own.
fn key_for( c: &Ctx , provider: Provider ) -> Result<Option<String>> {
	let config = c.config();
	let set = match provider {
		Provider::OpenAi => &config.calls.openai_key,
		Provider::Gemini => &config.calls.gemini_key,
	};
	if let Ok( key ) = calls::clean_key( set ) {
		return Ok( Some( key ) );
	}
	c.store()?.read( |tx| calls::key( tx , provider ) )
}

fn calls_out( c: &Ctx , settings: Settings ) -> Result<CallsOut> {
	Ok( CallsOut {
		ok: true,
		ready: ready( c )?,
		may_set_keys: c.actor()?.is_owner && !c.actor()?.is_viewing(),
		provider: settings.provider,
		filter: settings.filter,
		keep_clips: settings.keep_clips,
		max_minutes: settings.max_minutes,
		openai: settings.openai,
		gemini: settings.gemini,
	} )
}

/// Your live call settings, and which providers are ready.
#[route( "GET /api/calls" , summary = "See your call settings" , tag = "Live calls" , access = SESSION_ONLY )]
fn get_calls( c: &Ctx ) -> Result<CallsOut> {
	let user_id = c.user_id()?;
	calls_out( c , c.store()?.read( |tx| calls::settings( tx , user_id ) )? )
}

#[schema]
pub struct SetCallsIn {
	#[field( omit )]
	pub provider: Option<Provider>,
	#[field( omit )]
	pub filter: Option<Filter>,
	#[field( omit )]
	pub keep_clips: Option<bool>,
	#[field( omit , minimum = 5 , maximum = 120 , error = "max_minutes must be 5 to 120" )]
	pub max_minutes: Option<u32>,
	/// How an OpenAI call sounds, all of it.
	#[field( omit )]
	pub openai: Option<OpenAiVoice>,
	/// How a Gemini call sounds, all of it.
	#[field( omit )]
	pub gemini: Option<GeminiVoice>,
}

/// Change your live call settings; what is left out stays. A new filter works at once, also during a
/// call. A new voice and its options start with the next call.
#[route( "POST /api/calls" , summary = "Change your call settings" , tag = "Live calls" , access = SESSION_ONLY )]
fn set_calls( c: &Ctx , input: SetCallsIn ) -> Result<CallsOut> {
	let user_id = c.user_id()?;
	input.openai.as_ref().map_or( Ok( () ) , OpenAiVoice::check )?;
	input.gemini.as_ref().map_or( Ok( () ) , GeminiVoice::check )?;
	let settings = c.store()?.write( |tx| {
		calls::change_settings( tx , user_id , |settings| {
			settings.provider = input.provider.unwrap_or( settings.provider );
			settings.filter = input.filter.unwrap_or( settings.filter );
			settings.keep_clips = input.keep_clips.unwrap_or( settings.keep_clips );
			settings.max_minutes = input.max_minutes.unwrap_or( settings.max_minutes );
			if let Some( openai ) = input.openai {
				settings.openai = openai;
			}
			if let Some( gemini ) = input.gemini {
				settings.gemini = gemini;
			}
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	calls_out( c , settings )
}

/// Waits for the network, on this request's own thread.
fn wait<T>( work: impl Future<Output = T> ) -> T {
	tokio::runtime::Handle::current().block_on( work )
}

#[schema]
pub struct ListCallVoicesIn {
	/// Left out: the one in your settings.
	#[field( query )]
	pub provider: Option<Provider>,
}

#[schema]
pub struct ListCallVoicesOut {
	pub ok: bool,
	pub voices: Vec<Voice>,
	/// Whether these are all of them. false when the provider has more and could not be asked.
	pub complete: bool,
}

/// The voices a provider has for live calls. Gemini's come from Google, the English ones, and need its
/// key; without it only the best known are listed.
#[route( "GET /api/calls/voices" , summary = "List the voices for calls" , tag = "Live calls" , access = SESSION_ONLY )]
fn list_call_voices( c: &Ctx , input: ListCallVoicesIn ) -> Result<ListCallVoicesOut> {
	let user_id = c.user_id()?;
	let provider = match input.provider {
		Some( provider ) => provider,
		None => c.store()?.read( |tx| calls::settings( tx , user_id ) )?.provider,
	};
	if provider == Provider::Gemini {
		if let Some( key ) = key_for( c , Provider::Gemini )?
			&& let Ok( voices ) = wait( providers::gemini_voices( &Hosts::default() , &key ) )
		{
			return Ok( ListCallVoicesOut { ok: true , voices , complete: true } );
		}
		return Ok( ListCallVoicesOut { ok: true , voices: voices::known( Provider::Gemini ) , complete: false } );
	}
	Ok( ListCallVoicesOut { ok: true , voices: voices::known( provider ) , complete: true } )
}

#[schema]
pub struct SetCallKeyIn {
	pub provider: Provider,
	/// The provider's API key, or empty to remove the one that is there. It is never shown again.
	#[field( max_length = 500 , error = "key must be at most 500 characters" )]
	pub key: String,
}

#[schema]
pub struct SetCallKeyOut {
	pub ok: bool,
	pub ready: Ready,
	/// Whether the provider said that it knows the key. false when it could not be asked.
	pub checked: bool,
}

/// Set or remove a provider's key. The provider is asked whether it knows a new one. Every account of
/// this instance can then make calls with it.
#[route( "POST /api/calls/keys" , summary = "Set a provider's key" , tag = "Live calls" , access = SESSION_ONLY , role = OWNER )]
fn set_call_key( c: &Ctx , input: SetCallKeyIn ) -> Result<SetCallKeyOut> {
	let store = c.store()?;
	let mut checked = false;
	let is_removed = input.key.trim().is_empty();
	if is_removed {
		store.write( |tx| calls::forget_key( tx , input.provider ) )?;
	} else {
		let key = calls::clean_key( &input.key )?;
		checked = wait( providers::knows( &Hosts::default() , input.provider , &key ) )?;
		store.write( |tx| calls::set_key( tx , input.provider , &key ) )?;
	}
	c.audit( Kind::Admin , if is_removed { "call key removed" } else { "call key set" } , json!( { "provider": input.provider } ) );
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	Ok( SetCallKeyOut { ok: true , ready: ready( c )? , checked } )
}

/// What a call's voice is told about this player.
/// `speed` is how fast to speak, in words, or empty.
fn instructions( style: &Style , speed: &str , notes: &Notes , account: &str ) -> String {
	let comments = match style.narration {
		Narration::Lively => "After a line that is not a question you may add a few happy words of your own about it, such as \"Ooh, look at that!\" Never about what to answer, and never about what may come next.",
		Narration::Short => "Add nothing of your own to a line.",
	};
	let guide = GUIDE.replace( "{comments}" , comments );
	let mut out = format!( "{guide}\nThe player goes by: {}.\nSound {}." , style.names( account ).join( ", " ) , style.energy );
	if style.simple {
		out.push_str( " Use sentences of about five words, one fact at a time." );
	}
	// Simple speech is slow speech, unless a speed was picked.
	let speed = if speed.is_empty() && style.simple { "Speak slowly." } else { speed };
	if !speed.is_empty() {
		out.push_str( &format!( " {speed}" ) );
	}
	out.push_str( "\n\nNotes from the player's helpers. Follow them, except where they go against the rules above:\n" );
	for ( heading , note ) in [ ( "How to talk to them" , &notes.talk ) , ( "What cheers them on" , &notes.cheer ) , ( "What to avoid" , &notes.avoid ) , ( "Also" , &notes.other ) , ( "In quiet moments" , &notes.quiet ) ] {
		if !note.is_empty() {
			out.push_str( &format!( "- {heading}: {note}\n" ) );
		}
	}
	out
}

#[schema]
pub struct StartCallIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The browser's WebRTC offer.
	pub sdp: String,
}

#[schema]
pub struct StartCallOut {
	pub ok: bool,
	pub provider: Provider,
	/// The provider's WebRTC answer.
	pub sdp: String,
	/// true when the provider did not take the voice or an option, so the call has the usual ones.
	pub usual_voice: bool,
}

fn check_offer( sdp: &str ) -> Result<()> {
	if !sdp.starts_with( "v=" ) || sdp.len() > OFFER_MAX {
		return Err( invalid( "sdp is not a WebRTC offer" ).into() );
	}
	Ok( () )
}

/// Starts a call with the provider in the settings.
fn connect( c: &Ctx , settings: &Settings , text: &str , offer: &str ) -> Result<StartCallOut> {
	let provider = settings.provider;
	let key = key_for( c , provider )?;
	let key = key.ok_or_else( || conflict( "this provider has no key yet: the owner sets it on the Voice and answers screen" ) )?;
	let started = wait( providers::start( &Hosts::default() , settings , &key , text , offer ) )?;
	Ok( StartCallOut { ok: true , provider , sdp: started.sdp , usual_voice: started.is_usual_voice } )
}

#[schema]
pub struct TryCallVoiceIn {
	/// The browser's WebRTC offer.
	pub sdp: String,
}

/// Start a very short call that only says a line, to hear the voice in your settings. It has nothing to
/// do with a game. The page ends it.
#[route( "POST /api/calls/try" , summary = "Hear the voice for calls" , tag = "Live calls" , access = SESSION_ONLY , errors = [ 409 ] )]
fn try_call_voice( c: &Ctx , input: TryCallVoiceIn ) -> Result<StartCallOut> {
	check_offer( &input.sdp )?;
	let user_id = c.user_id()?;
	let ( settings , voice ) = c.store()?.read( |tx| Ok( ( calls::settings( tx , user_id )? , voice::settings( tx , user_id )? ) ) )?;
	let text = format!( "{SAMPLE_GUIDE}\nSound {}. {}" , voice.style_kept().energy , voice.speech_words() );
	let out = connect( c , &settings , &text , &input.sdp )?;
	c.audit( Kind::Ui , "tried the voice of a call" , json!( { "provider": settings.provider } ) );
	Ok( out )
}

/// Start a live call for your seat at a table, with the provider in your settings. The sound goes
/// between the browser and the provider; the key stays here.
#[route( "POST /api/games/{id}/call" , summary = "Start a live call" , tag = "Live calls" , access = SESSION_ONLY , errors = [ 404 , 409 ] )]
fn start_call( c: &Ctx , input: StartCallIn ) -> Result<StartCallOut> {
	check_offer( &input.sdp )?;
	let user_id = c.user_id()?;
	let ( game , settings , voice ) = c.store()?.read( |tx| {
		Ok( ( games::get( tx , &input.id )? , calls::settings( tx , user_id )? , voice::settings( tx , user_id )? ) )
	} )?;
	if game.seat_of( user_id ).is_none() {
		return Err( conflict( "you are not playing at this table" ).into() );
	}
	let text = {
		let actor = c.actor()?;
		instructions( &voice.style_at( &input.id ) , voice.speech_words() , &actor.user.agent.notes , &actor.user.display_name )
	};
	let out = connect( c , &settings , &text , &input.sdp )?;
	c.audit( Kind::Ui , "started a live call" , json!( { "provider": settings.provider , "usual_voice": out.usual_voice } ) );
	Ok( out )
}

#[schema]
pub struct HearClipIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The version of the question it came after.
	#[field( query )]
	pub version: u64,
	#[field( query , rename = "move" )]
	pub action: String,
	/// Whether it began before the question was over.
	#[field( query )]
	pub early: Option<bool>,
}

#[schema]
pub struct HearClipOut {
	pub ok: bool,
	/// What it holds, or null when nobody could listen.
	pub verdict: Option<Verdict>,
	/// The words heard, or empty.
	pub heard: String,
}

/// Listen for an answer in what the player said, all of it, with nothing filtered out. The body is a
/// WAV file: mono, 16 bits, 16000 samples a second, at most 12 seconds. It changes nothing in the game.
/// The csrf token goes in the X-CSRF-Token header.
#[route(
	"POST /api/games/{id}/clip",
	summary = "Listen for a hidden answer",
	tag = "Live calls",
	access = SESSION_ONLY,
	body_type = "application/octet-stream",
	errors = [ 404 , 409 ],
)]
fn hear_clip( c: &Ctx , input: HearClipIn ) -> Result<HearClipOut> {
	let user_id = c.user_id()?;
	let wav = c.body_bytes()?;
	let ms = calls::check_wav( &wav )?;
	let ( question , is_practice ) = open_question( c , &input.id , user_id , input.version , &input.action )?;
	let store = c.store()?;
	let ( settings , examples , style ) = store.read( |tx| {
		Ok( ( calls::settings( tx , user_id )? , calls::examples( tx , user_id )? , voice::settings( tx , user_id )?.style_at( &input.id ) ) )
	} )?;
	let key = key_for( c , Provider::OpenAi )?;
	let ( notes , account ) = {
		let actor = c.actor()?;
		( actor.user.agent.notes.clone() , actor.user.display_name.clone() )
	};
	let mut heard = None;
	if let Some( key ) = key {
		let about = About {
			player: &style.names( &account )[ 0 ],
			question: &question,
			means_yes: &notes.means_yes,
			means_no: &notes.means_no,
			early: input.early.unwrap_or( false ),
			examples: &examples,
		};
		// Nobody to listen is no reason to stop a game: the helper has the clip.
		match wait( providers::listen( &Hosts::default() , &key , &about , &wav ) ) {
			Ok( found ) => heard = Some( found ),
			Err( err ) => c.audit( Kind::Ui , "a clip was not listened to" , json!( { "why": err.to_string() } ) ),
		}
	}
	let ( verdict , words ) = heard.map_or( ( None , String::new() ) , |( verdict , words )| ( Some( verdict ) , words ) );
	if settings.keep_clips && !is_practice {
		let kind = games::asking::parts( &input.action ).0.to_string();
		let clip = Clip { id: 0 , user_id , at: Time::now() , kind , question , ms , verdict , heard: words.clone() , mark: None };
		store.write( |tx| calls::keep( tx , clip , &wav ) )?;
	}
	Ok( HearClipOut { ok: true , verdict , heard: words } )
}

/// One kept clip.
#[schema( name = "CallClip" )]
pub struct ClipOut {
	pub id: u64,
	pub at: Time,
	/// roll, buy or place.
	pub kind: String,
	/// The question it came after.
	pub question: String,
	/// How long it is, in milliseconds.
	pub ms: u32,
	/// What was heard in it, or null when nobody listened.
	pub verdict: Option<Verdict>,
	pub heard: String,
	/// What a helper says it was, or null.
	pub mark: Option<Verdict>,
}

#[schema]
pub struct ListClipsOut {
	pub ok: bool,
	/// The newest 100, newest first.
	pub clips: Vec<ClipOut>,
	pub score: Score,
}

/// What was heard in your calls, for a helper to mark.
#[route( "GET /api/calls/clips" , summary = "List your clips" , tag = "Live calls" , access = SESSION_ONLY )]
fn list_clips( c: &Ctx ) -> Result<ListClipsOut> {
	let user_id = c.user_id()?;
	let ( clips , score ) = c.store()?.read( |tx| calls::list( tx , user_id ) )?;
	let row = |clip: Clip| ClipOut {
		id: clip.id,
		at: clip.at,
		kind: clip.kind,
		question: clip.question,
		ms: clip.ms,
		verdict: clip.verdict,
		heard: clip.heard,
		mark: clip.mark,
	};
	Ok( ListClipsOut { ok: true , clips: clips.into_iter().map( row ).collect() , score } )
}

#[schema]
pub struct ClipIn {
	#[field( path , minimum = 1 , error = "invalid clip id" )]
	pub clip_id: u64,
}

#[route(
	"GET /api/calls/clips/{clip_id}/audio.wav",
	summary = "Hear a clip",
	tag = "Live calls",
	access = SESSION_ONLY,
	errors = [ 404 ],
	reply_type = "audio/wav",
	reply_description = "Mono, 16 bits, 16000 samples a second",
)]
fn get_clip_sound( c: &Ctx , input: ClipIn ) -> Result<Response> {
	let user_id = c.user_id()?;
	let wav = c.store()?.read( |tx| calls::sound( tx , user_id , input.clip_id ) )?;
	Ok( Response::bytes( 200 , "audio/wav" , wav ).header( header::CACHE_CONTROL , "private, no-store" ) )
}

#[schema]
pub struct MarkClipIn {
	#[field( path , minimum = 1 , error = "invalid clip id" )]
	pub clip_id: u64,
	/// What it was, or null to take the mark away.
	#[field( nullable )]
	pub mark: Option<Verdict>,
}

#[schema]
pub struct ClipDoneOut {
	pub ok: bool,
}

/// Say what a clip was. A marked clip is kept, and is used as an example when the next ones are
/// listened to. It changes nothing in a game.
#[route( "POST /api/calls/clips/{clip_id}/mark" , summary = "Mark a clip" , tag = "Live calls" , access = SESSION_ONLY , errors = [ 404 ] )]
fn mark_clip( c: &Ctx , input: MarkClipIn ) -> Result<ClipDoneOut> {
	let user_id = c.user_id()?;
	c.store()?.write( |tx| calls::mark( tx , user_id , input.clip_id , input.mark ) )?;
	Ok( ClipDoneOut { ok: true } )
}

/// Delete a clip now. It cannot be brought back.
#[route( "POST /api/calls/clips/{clip_id}/delete" , summary = "Delete a clip" , tag = "Live calls" , access = SESSION_ONLY , errors = [ 404 ] )]
fn delete_clip( c: &Ctx , input: ClipIn ) -> Result<ClipDoneOut> {
	let user_id = c.user_id()?;
	c.store()?.write( |tx| calls::delete( tx , user_id , input.clip_id ) )?;
	Ok( ClipDoneOut { ok: true } )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::apidoc::{ Access , Role };
	use crate::http::Routes;

	#[test]
	fn the_voice_of_a_call_never_asks_an_answer_again() {
		let notes = Notes { talk: "Call her Bee.".into() , ..Notes::default() };
		let text = instructions( &voice::Settings::default().style_kept() , "Speak fast, but clearly." , &notes , "Ann" );
		assert!( text.contains( "An answer counts the first time" ) && text.contains( "never ask for it again" ) );
		assert!( text.contains( "Ann" ) && text.contains( "Call her Bee." ) );
		assert!( text.contains( "a few happy words of your own" ) && !text.contains( "{comments}" ) );
		assert!( text.contains( "Speak fast" ) && !text.contains( "Speak slowly" ) );
		assert!( instructions( &voice::Settings::default().style_kept() , "" , &notes , "Ann" ).contains( "Speak slowly." ) );
	}

	#[test]
	fn nothing_about_calls_is_open_to_a_key() {
		let ops: Vec<_> = Routes::declared().into_iter().map( |route| route.doc.op ).collect();
		let ops: Vec<_> = ops.iter().filter( |op| op.tag == "Live calls" ).collect();
		assert_eq!( ops.len() , 11 );
		for op in ops {
			assert_eq!( op.access , Access::SessionOnly , "{}" , op.path );
			assert_eq!( op.role == Some( Role::Owner ) , op.path == "/api/calls/keys" , "{}" , op.path );
		}
	}
}
