//! Live voice calls: what an account has chosen for them, the providers' keys,
//! and the clips of what was heard.
//!
//! A call runs between the browser and the provider. The server only starts it,
//! so that a key never leaves here, and has a clip listened to when an answer
//! may be hidden in repeated words (`calls/providers.rs`).

pub mod providers;
pub mod voices;

use macros::schema;
use serde::{ Deserialize , Serialize };

use crate::db::{ CALL_CLIPS , CALL_KEYS , CALL_SETTINGS , CALL_SOUNDS , SealedField , Tx };
use crate::encryption;
use crate::errors::{ Result , invalid , invalid_field , not_found };
use crate::time::Time;
use voices::{ GeminiVoice , OpenAiVoice };

/// The field rotation re-seals (DATA-29).
pub const SEALED_FIELD: SealedField = SealedField { bucket: CALL_KEYS , field: "key" , purpose: "calls" };

/// A clip nobody has marked is kept this long, and no more than this many.
const KEEP_DAYS: i64 = 30;
const KEEP_UNMARKED: usize = 500;
/// The clips one list shows, the newest ones.
const LISTED: usize = 100;
/// The marked clips sent along as examples, for each answer.
const EXAMPLES_EACH: usize = 1;
/// Examples are short: a long one says little more and costs more.
const EXAMPLE_BYTES: usize = 200_000;
/// Sixteen thousand samples a second, of two bytes each.
pub const CLIP_RATE: u32 = 16_000;
const CLIP_SECONDS: usize = 12;
const WAV_HEADER: usize = 44;

/// Who speaks and listens in a call.
#[schema( name = "CallProvider" )]
pub enum Provider {
	#[field( rename = "openai" )]
	OpenAi,
	Gemini,
}

/// What of the player's sound may interrupt the voice. All of it is listened to either way.
#[schema( name = "CallFilter" )]
pub enum Filter {
	/// Every sound goes to the voice.
	Everything,
	/// Close repeats from the last few seconds are left out.
	Gentle,
	/// More repeats are left out, over a longer time.
	Calm,
}

/// What a clip holds.
#[schema( name = "CallVerdict" )]
pub enum Verdict {
	Yes,
	No,
	NotAnAnswer,
	Unsure,
}

#[derive( Debug , Clone , Serialize , Deserialize )]
#[serde( default )]
pub struct Settings {
	pub provider: Provider,
	pub filter: Filter,
	pub keep_clips: bool,
	pub max_minutes: u32,
	pub openai: OpenAiVoice,
	pub gemini: GeminiVoice,
}

impl Default for Settings {
	fn default() -> Settings {
		Settings {
			provider: Provider::OpenAi,
			filter: Filter::Gentle,
			keep_clips: true,
			max_minutes: 30,
			openai: OpenAiVoice::default(),
			gemini: GeminiVoice::default(),
		}
	}
}

/// A provider's key, as it is stored. Each instance has its own.
#[derive( Serialize , Deserialize )]
struct ProviderKey {
	/// Sealed with the `calls` subkey.
	key: String,
	set_at: Time,
}

/// What was heard after a question, and what it was taken for.
#[derive( Debug , Clone , Serialize , Deserialize )]
pub struct Clip {
	pub id: u64,
	pub user_id: u64,
	pub at: Time,
	pub kind: String,
	/// The question it came after.
	pub question: String,
	pub ms: u32,
	/// What was heard in it, or `None` when nobody listened.
	pub verdict: Option<Verdict>,
	pub heard: String,
	/// What a helper says it was.
	pub mark: Option<Verdict>,
}

pub fn settings( tx: &Tx , user_id: u64 ) -> Result<Settings> {
	Ok( tx.get( CALL_SETTINGS , user_id )?.unwrap_or_default() )
}

pub fn change_settings( tx: &Tx , user_id: u64 , work: impl FnOnce( &mut Settings ) ) -> Result<Settings> {
	let mut settings = settings( tx , user_id )?;
	work( &mut settings );
	tx.put( CALL_SETTINGS , user_id , &settings )?;
	super::mirrors::settings_changed( tx , user_id )?;
	Ok( settings )
}

/// Another account takes these settings. The recordings stay where they are.
pub fn copy_settings( tx: &Tx , from: u64 , to: u64 ) -> Result<()> {
	tx.put( CALL_SETTINGS , to , &settings( tx , from )? )
}

/// Checks the look of a key, so that a wrong paste is refused at once.
pub fn provider_named( name: &str ) -> Result<Provider> {
	[ Provider::OpenAi , Provider::Gemini ]
		.into_iter()
		.find( |provider| provider.as_str() == name )
		.ok_or_else( || invalid_field( "provider" , "the provider must be openai or gemini" ).into() )
}

pub fn clean_key( key: &str ) -> Result<String> {
	let key = key.trim();
	if !( 20..=400 ).contains( &key.len() ) || !key.bytes().all( |byte| byte.is_ascii_graphic() ) {
		return Err( invalid_field( "key" , "that does not look like a key" ).into() );
	}
	Ok( key.to_string() )
}

pub fn set_key( tx: &Tx , provider: Provider , key: &str ) -> Result<()> {
	let record = ProviderKey { key: tx.key( SEALED_FIELD.purpose ).seal_text( key ) , set_at: Time::now() };
	tx.put( CALL_KEYS , provider.as_str() , &record )
}

pub fn forget_key( tx: &Tx , provider: Provider ) -> Result<bool> {
	tx.delete( CALL_KEYS , provider.as_str() )
}

pub fn has_key( tx: &Tx , provider: Provider ) -> Result<bool> {
	Ok( tx.get::<ProviderKey>( CALL_KEYS , provider.as_str() )?.is_some() )
}

pub fn key( tx: &Tx , provider: Provider ) -> Result<Option<String>> {
	let Some( record ) = tx.get::<ProviderKey>( CALL_KEYS , provider.as_str() )? else { return Ok( None ) };
	let opened = tx.key( SEALED_FIELD.purpose ).open_text( &record.key );
	opened.map( Some ).map_err( |_| anyhow::anyhow!( "a provider's key does not open: probably the wrong secret.key" ) )
}

// ---------------------------------------------------------------------------
// Clips

fn clip_key( user_id: u64 , id: u64 ) -> Vec<u8> {
	[ user_id.to_be_bytes() , id.to_be_bytes() ].concat()
}

/// Checks that the bytes are a short recording as the page makes them: mono,
/// 16 bits, 16 kHz, with the plain header. Answers its length in milliseconds.
pub fn check_wav( wav: &[ u8 ] ) -> Result<u32> {
	let short = |at: usize| u16::from_le_bytes( [ wav[ at ] , wav[ at + 1 ] ] );
	let long = |at: usize| u32::from_le_bytes( [ wav[ at ] , wav[ at + 1 ] , wav[ at + 2 ] , wav[ at + 3 ] ] );
	let is_wav = wav.len() > WAV_HEADER
		&& wav.starts_with( b"RIFF" )
		&& &wav[ 8..16 ] == b"WAVEfmt "
		&& &wav[ 36..40 ] == b"data"
		&& ( short( 20 ) , short( 22 ) , long( 24 ) , short( 34 ) ) == ( 1 , 1 , CLIP_RATE , 16 )
		&& long( 40 ) as usize == wav.len() - WAV_HEADER;
	if !is_wav {
		return Err( invalid( "the clip must be a WAV file: mono, 16 bits, 16000 samples a second" ).into() );
	}
	let samples = ( wav.len() - WAV_HEADER ) / 2;
	if samples > CLIP_SECONDS * CLIP_RATE as usize {
		return Err( invalid( format!( "the clip must be at most {CLIP_SECONDS} seconds" ) ).into() );
	}
	Ok( ( samples * 1_000 / CLIP_RATE as usize ) as u32 )
}

/// Keeps a clip. The oldest unmarked ones make room.
pub fn keep( tx: &Tx , mut clip: Clip , wav: &[ u8 ] ) -> Result<Clip> {
	clip.id = tx.next_id( CALL_CLIPS )?;
	let key = clip_key( clip.user_id , clip.id );
	tx.put( CALL_CLIPS , &key , &clip )?;
	tx.put( CALL_SOUNDS , &key , &encryption::base64( wav ) )?;
	let unmarked: Vec<Clip> = all( tx , clip.user_id )?.into_iter().filter( |clip| clip.mark.is_none() ).collect();
	for old in unmarked.iter().rev().skip( KEEP_UNMARKED ) {
		remove( tx , old )?;
	}
	Ok( clip )
}

/// Every clip of an account, the oldest first.
fn all( tx: &Tx , user_id: u64 ) -> Result<Vec<Clip>> {
	Ok( tx.entries_from( CALL_CLIPS , &user_id.to_be_bytes() )?.into_iter().map( |( _ , clip )| clip ).collect() )
}

/// How often what was heard is what a helper marked.
#[schema( name = "CallScore" )]
pub struct Score {
	pub marked: usize,
	pub right: usize,
}

/// The newest clips, newest first, and how well they were understood.
pub fn list( tx: &Tx , user_id: u64 ) -> Result<( Vec<Clip> , Score )> {
	let mut clips = all( tx , user_id )?;
	let judged = || clips.iter().filter( |clip| clip.mark.is_some() && clip.verdict.is_some() );
	let score = Score { marked: judged().count() , right: judged().filter( |clip| clip.mark == clip.verdict ).count() };
	clips.reverse();
	clips.truncate( LISTED );
	Ok( ( clips , score ) )
}

fn remove( tx: &Tx , clip: &Clip ) -> Result<()> {
	let key = clip_key( clip.user_id , clip.id );
	tx.delete( CALL_CLIPS , &key )?;
	tx.delete( CALL_SOUNDS , &key )?;
	Ok( () )
}

pub fn sound( tx: &Tx , user_id: u64 , id: u64 ) -> Result<Vec<u8>> {
	let text: Option<String> = tx.get( CALL_SOUNDS , clip_key( user_id , id ) )?;
	text.and_then( |text| encryption::from_base64( &text ) ).ok_or_else( || not_found( "no such clip" ).into() )
}

/// Marks a clip with what it was, or takes the mark away.
pub fn mark( tx: &Tx , user_id: u64 , id: u64 , mark: Option<Verdict> ) -> Result<()> {
	let clip = tx.update::<Clip>( CALL_CLIPS , clip_key( user_id , id ) , |clip| {
		clip.mark = mark;
		Ok( () )
	} )?;
	clip.map( |_| () ).ok_or_else( || not_found( "no such clip" ).into() )
}

pub fn delete( tx: &Tx , user_id: u64 , id: u64 ) -> Result<()> {
	let clip: Option<Clip> = tx.get( CALL_CLIPS , clip_key( user_id , id ) )?;
	remove( tx , &clip.ok_or_else( || not_found( "no such clip" ) )? )
}

/// The newest marked clips, for the listener to compare with.
pub fn examples( tx: &Tx , user_id: u64 ) -> Result<Vec<( Verdict , Vec<u8> )>> {
	let clips = all( tx , user_id )?;
	let mut out = Vec::new();
	for wanted in [ Verdict::Yes , Verdict::No , Verdict::NotAnAnswer ] {
		let mut found = 0;
		for clip in clips.iter().rev().filter( |clip| clip.mark == Some( wanted ) ) {
			let wav = sound( tx , user_id , clip.id )?;
			if wav.len() <= EXAMPLE_BYTES {
				out.push( ( wanted , wav ) );
				found += 1;
			}
			if found == EXAMPLES_EACH {
				break;
			}
		}
	}
	Ok( out )
}

/// Drops the clips nobody marked in time (DATA-20).
pub fn purge( tx: &Tx ) -> Result<usize> {
	purge_at( tx , Time::now() )
}

fn purge_at( tx: &Tx , now: Time ) -> Result<usize> {
	let oldest = now.plus_minutes( -KEEP_DAYS * 24 * 60 );
	let old: Vec<Clip> = tx.list::<Clip>( CALL_CLIPS )?.into_iter().filter( |clip| clip.mark.is_none() && clip.at < oldest ).collect();
	for clip in &old {
		remove( tx , clip )?;
	}
	Ok( old.len() )
}

/// An account is gone, and its clips with it.
pub fn account_gone( tx: &Tx , user_id: u64 ) -> Result<()> {
	for clip in all( tx , user_id )? {
		remove( tx , &clip )?;
	}
	tx.delete( CALL_SETTINGS , user_id )?;
	Ok( () )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::models::credentials::test_support::store;

	pub( super ) fn wav( samples: usize ) -> Vec<u8> {
		let bytes = ( samples * 2 ) as u32;
		let mut out = b"RIFF".to_vec();
		out.extend( ( bytes + 36 ).to_le_bytes() );
		out.extend( b"WAVEfmt " );
		out.extend( 16u32.to_le_bytes() );
		out.extend( [ 1u16 , 1 ].map( u16::to_le_bytes ).concat() );
		out.extend( [ CLIP_RATE , CLIP_RATE * 2 ].map( u32::to_le_bytes ).concat() );
		out.extend( [ 2u16 , 16 ].map( u16::to_le_bytes ).concat() );
		out.extend( b"data" );
		out.extend( bytes.to_le_bytes() );
		out.resize( out.len() + samples * 2 , 0 );
		out
	}

	fn clip( user_id: u64 , mark: Option<Verdict> , at: Time ) -> Clip {
		Clip { id: 0 , user_id , at , kind: "roll".into() , question: "Want to roll?".into() , ms: 500 , verdict: Some( Verdict::Yes ) , heard: "no no yes".into() , mark }
	}

	#[test]
	fn a_key_opens_only_here_and_is_sealed_in_the_record() {
		let ( _folder , store ) = store();
		let secret = "sk-test-0123456789abcdefghij";
		store.write( |tx| set_key( tx , Provider::OpenAi , &clean_key( &format!( " {secret}\n" ) )? ) ).unwrap();
		let raw = store.read( |tx| Ok( tx.get::<serde_json::Value>( CALL_KEYS , "openai" )?.unwrap().to_string() ) ).unwrap();
		assert!( !raw.contains( secret ) , "{raw}" );
		assert_eq!( store.read( |tx| key( tx , Provider::OpenAi ) ).unwrap().as_deref() , Some( secret ) );
		assert!( !store.read( |tx| has_key( tx , Provider::Gemini ) ).unwrap() );
		assert!( store.write( |tx| forget_key( tx , Provider::OpenAi ) ).unwrap() );
		assert!( store.read( |tx| key( tx , Provider::OpenAi ) ).unwrap().is_none() );
		for bad in [ "" , "short" , "sk-with a space in the middle of it" , "sk-é0123456789abcdefghij" ] {
			assert!( clean_key( bad ).is_err() , "{bad}" );
		}
	}

	#[test]
	fn only_the_right_kind_of_recording_is_taken() {
		assert_eq!( check_wav( &wav( 8_000 ) ).unwrap() , 500 );
		assert!( check_wav( b"" ).is_err() && check_wav( &wav( 0 ) ).is_err() );
		assert!( check_wav( &wav( 8_000 )[ .. 9_000 ] ).is_err() );
		assert!( check_wav( &wav( CLIP_RATE as usize * 13 ) ).is_err() );
		let mut fast = wav( 100 );
		fast[ 24..28 ].copy_from_slice( &48_000u32.to_le_bytes() );
		assert!( check_wav( &fast ).is_err() );
	}

	#[test]
	fn the_purge_keeps_marked_clips_and_an_account_sees_its_own() {
		let ( _folder , store ) = store();
		let now = Time::now();
		let old = now.plus_minutes( -31 * 24 * 60 );
		let add = |user_id , mark , at| store.write( |tx| keep( tx , clip( user_id , mark , at ) , &wav( 100 ) ) ).unwrap().id;
		let ( gone , marked , new , other ) = ( add( 1 , None , old ) , add( 1 , Some( Verdict::No ) , old ) , add( 1 , None , now ) , add( 2 , None , now ) );
		assert_eq!( store.write( |tx| purge_at( tx , now ) ).unwrap() , 1 );
		let ( clips , score ) = store.read( |tx| list( tx , 1 ) ).unwrap();
		assert_eq!( clips.iter().map( |clip| clip.id ).collect::<Vec<_>>() , [ new , marked ] );
		assert_eq!( ( score.marked , score.right ) , ( 1 , 0 ) );
		assert!( store.read( |tx| sound( tx , 1 , gone ) ).is_err() );
		// Another account's clip is not there, to hear, mark or delete.
		assert!( store.read( |tx| sound( tx , 1 , other ) ).is_err() );
		assert!( store.write( |tx| mark( tx , 1 , other , Some( Verdict::Yes ) ) ).is_err() );
		assert!( store.write( |tx| delete( tx , 1 , other ) ).is_err() );
		assert_eq!( store.read( |tx| examples( tx , 1 ) ).unwrap() , [ ( Verdict::No , wav( 100 ) ) ] );
		store.write( |tx| account_gone( tx , 1 ) ).unwrap();
		assert!( store.read( |tx| list( tx , 1 ) ).unwrap().0.is_empty() );
		assert_eq!( store.read( |tx| list( tx , 2 ) ).unwrap().0.len() , 1 );
	}
}
