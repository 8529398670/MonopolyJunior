//! What is said to the providers of live calls: starting a call, checking a
//! key, and having a clip listened to. Only the hosts named here are asked, and
//! an answer that is not a success never carries the provider's text along,
//! which could have the key in it.
//!
//! Every function waits for the network: call it from a request's own thread,
//! and never inside a transaction.

use std::time::Duration;

use reqwest::{ Method , Response };
use serde_json::{ Value , json };

use super::{ Provider , Verdict };
use crate::encryption;
use crate::errors::{ Refusal , Result , invalid_field , refuse };

const OPENAI_MODEL: &str = "gpt-live-1.2";
const OPENAI_VOICE: &str = "marin";
const LISTENER_MODEL: &str = "gpt-6.3-astra";
const GEMINI_MODEL: &str = "gemini-live-duplex-1";
const GEMINI_VOICE: &str = "Fola";
/// A call that has not started by then leaves the player waiting.
const START_WAIT: Duration = Duration::from_secs( 15 );
/// The game holds still while a clip is listened to.
const LISTEN_WAIT: Duration = Duration::from_secs( 12 );
const REPLY_BYTES: usize = 1 << 20;
const HEARD_CHARS: usize = 300;

/// Where the providers are.
pub struct Hosts {
	pub openai: String,
	pub gemini: String,
}

impl Default for Hosts {
	fn default() -> Hosts {
		Hosts { openai: "https://api.openai.com".into() , gemini: "https://generativelanguage.googleapis.com".into() }
	}
}

fn unreachable( provider: Provider ) -> Refusal {
	refuse( 503 , format!( "{} did not answer: try again" , name( provider ) ) )
}

fn name( provider: Provider ) -> &'static str {
	match provider {
		Provider::OpenAi => "OpenAI",
		Provider::Gemini => "Gemini",
	}
}

/// What a status says, in words of our own.
fn check( provider: Provider , status: u16 ) -> Result<() , Refusal> {
	let name = name( provider );
	Err( match status {
		200..300 => return Ok( () ),
		401 | 403 => refuse( 503 , format!( "{name} refused the key" ) ),
		402 | 429 => refuse( 503 , format!( "{name} has reached the limit of the account: check its credit" ) ),
		404 => refuse( 503 , format!( "{name} does not offer this model to the account" ) ),
		_ => refuse( 503 , format!( "{name} answered with an error ({status})" ) ),
	} )
}

/// One request and its answer as JSON.
async fn ask( provider: Provider , method: Method , url: &str , key: &str , body: Option<&Value> , wait: Duration ) -> Result<Value> {
	let client = reqwest::Client::builder().no_proxy().redirect( reqwest::redirect::Policy::none() ).timeout( wait ).build()?;
	let mut request = client.request( method , url );
	request = match provider {
		Provider::OpenAi => request.bearer_auth( key ),
		Provider::Gemini => request.header( "x-goog-api-key" , key ),
	};
	if let Some( body ) = body {
		request = request.header( "content-type" , "application/json" ).body( body.to_string() );
	}
	let reply = request.send().await.map_err( |_| unreachable( provider ) )?;
	let status = reply.status().as_u16();
	let text = read( reply ).await.ok_or_else( || unreachable( provider ) )?;
	// Gemini says 400 for a key it does not know.
	if provider == Provider::Gemini && status == 400 && text.contains( "API_KEY_INVALID" ) {
		check( provider , 401 )?;
	}
	check( provider , status )?;
	Ok( serde_json::from_str( &text ).map_err( |_| unreachable( provider ) )? )
}

async fn read( mut reply: Response ) -> Option<String> {
	let mut bytes = Vec::new();
	while let Some( part ) = reply.chunk().await.ok()? {
		bytes.extend_from_slice( &part );
		if bytes.len() > REPLY_BYTES {
			return None;
		}
	}
	String::from_utf8( bytes ).ok()
}

/// Asks the provider whether it knows the key. `Ok( false )`: it could not be
/// asked just now.
pub async fn knows( hosts: &Hosts , provider: Provider , key: &str ) -> Result<bool> {
	let url = match provider {
		Provider::OpenAi => format!( "{}/v1/models" , hosts.openai ),
		Provider::Gemini => format!( "{}/v1beta/models?pageSize=1" , hosts.gemini ),
	};
	match ask( provider , Method::GET , &url , key , None , START_WAIT ).await {
		Ok( _ ) => Ok( true ),
		Err( err ) if err.to_string().ends_with( "refused the key" ) => {
			Err( invalid_field( "key" , format!( "{} does not know that key" , name( provider ) ) ).into() )
		}
		Err( _ ) => Ok( false ),
	}
}

/// Starts a call: the browser's offer goes in, the provider's answer comes out.
pub async fn start( hosts: &Hosts , provider: Provider , key: &str , instructions: &str , offer: &str ) -> Result<String> {
	let answer = match provider {
		Provider::OpenAi => {
			let body = json!( {
				"session": {
					"model": OPENAI_MODEL,
					"instructions": instructions,
					"audio": { "output": { "voice": OPENAI_VOICE } },
					"speech_eagerness": "low",
					"delegation": { "type": "client" },
					"store": false,
				},
				"transport": { "type": "webrtc" , "sdp": offer },
			} );
			let url = format!( "{}/v1/live/sessions" , hosts.openai );
			ask( provider , Method::POST , &url , key , Some( &body ) , START_WAIT ).await?[ "transport" ][ "sdp" ].take()
		}
		Provider::Gemini => {
			let body = json!( {
				"model": GEMINI_MODEL,
				"store": false,
				"system_instruction": format!( "{instructions}\n\n{GEMINI_LINES}" ),
				"tools": [ {
					"type": "function",
					"name": "what_now",
					"description": "Waits for the next line of the game and answers with it. Say the line, then call this again.",
					"parameters": { "type": "object" , "properties": {} },
				} ],
				"generation_config": {
					"thinking_level": "low",
					"speech_config": [ { "voice": GEMINI_VOICE , "language": "en-US" } ],
				},
			} );
			let made = ask( provider , Method::POST , &format!( "{}/v1beta/interactions" , hosts.gemini ) , key , Some( &body ) , START_WAIT ).await?;
			let id = made[ "id" ].as_str().filter( |id| is_plain( id ) ).ok_or_else( || unreachable( provider ) )?.to_string();
			let at = format!( "{}/v1beta/interactions/{id}" , hosts.gemini );
			let pass = ask( provider , Method::POST , &format!( "{at}/auth_tokens" ) , key , Some( &json!( {} ) ) , START_WAIT ).await?;
			let pass = pass[ "auth_token" ].as_str().ok_or_else( || unreachable( provider ) )?.to_string();
			let mut url = reqwest::Url::parse( &format!( "{at}:webrtc" ) )?;
			url.query_pairs_mut().append_pair( "auth_token" , &pass );
			ask( provider , Method::POST , url.as_str() , key , Some( &json!( { "offer_sdp": offer } ) ) , START_WAIT ).await?[ "answer_sdp" ].take()
		}
	};
	match answer {
		Value::String( sdp ) if sdp.starts_with( "v=" ) => Ok( sdp ),
		_ => Err( unreachable( provider ).into() ),
	}
}

/// Gemini takes no text during a call, so it fetches each line with a tool.
const GEMINI_LINES: &str = "The game's lines come from the tool what_now. Call it as soon as the call starts. When it answers with a line, say the line, then call it again. When it answers with no line, say nothing and call it again. Never tell the player about the tool. Model interruption frequency: LOW.";

/// An id that can stand in an address as it is.
fn is_plain( id: &str ) -> bool {
	!id.is_empty() && id.len() <= 200 && id.bytes().all( |byte| byte.is_ascii_alphanumeric() || b"-_.".contains( &byte ) )
}

/// What the listener is told about a clip.
pub struct About<'a> {
	pub player: &'a str,
	pub question: &'a str,
	pub means_yes: &'a str,
	pub means_no: &'a str,
	/// Whether the clip began before the question was over.
	pub early: bool,
	pub examples: &'a [ ( Verdict , Vec<u8> ) ],
}

/// Has a clip listened to for an answer hidden in it.
pub async fn listen( hosts: &Hosts , key: &str , about: &About<'_> , wav: &[ u8 ] ) -> Result<( Verdict , String )> {
	let sound = |wav: &[ u8 ]| json!( { "type": "input_audio" , "audio_url": format!( "data:audio/wav;base64,{}" , encryption::base64( wav ) ) } );
	let text = |text: String| json!( { "type": "input_text" , "text": text } );
	let mut parts = vec![ text( task( about ) ) ];
	for ( verdict , example ) in about.examples {
		parts.push( text( format!( "An earlier recording of the same player. Their helper says it was: {verdict}" ) ) );
		parts.push( sound( example ) );
	}
	parts.push( text( "The recording to decide about:".into() ) );
	parts.push( sound( wav ) );
	let body = json!( { "model": LISTENER_MODEL , "store": false , "input": [ { "role": "user" , "content": parts } ] } );
	let reply = ask( Provider::OpenAi , Method::POST , &format!( "{}/v1/responses" , hosts.openai ) , key , Some( &body ) , LISTEN_WAIT ).await?;
	Ok( verdict_in( &said( &reply ) ) )
}

fn task( about: &About ) -> String {
	let or_none = |text: &str| if text.trim().is_empty() { "nothing noted".to_string() } else { text.lines().collect::<Vec<_>>().join( "; " ) };
	let early = if about.early { "\nThe recording began while the question was still being asked, so its first part may have nothing to do with it." } else { "" };
	format!(
		"You listen to a short recording of {player}, who plays a board game by answering yes or no. {player} has palilalia: \
words are repeated many times without being meant. A real answer may be hidden between the repeats.\n\
The game had just asked: \"{question}\"{early}\n\
What the helpers noted as yes: {yes}\n\
What the helpers noted as no: {no}\n\n\
Decide whether {player} answers in this recording. Signs of a real answer: a word that breaks out of a run, a change of \
word, tone, loudness or speed, a word on its own after a pause, or one that ends the run. Signs of none: an even run of \
one word, or words from before the question.\n\
Never guess. If there may be an answer but it is not clear, say unsure: nobody will ask {player} again.\n\n\
Reply with one line only: yes, no, not_an_answer or unsure, then a | and the words you hear, in order.",
		player = about.player,
		question = about.question,
		yes = or_none( about.means_yes ),
		no = or_none( about.means_no ),
	)
}

/// The text of a reply, wherever it is in it.
fn said( reply: &Value ) -> String {
	let items = reply[ "output" ].as_array().into_iter().flatten();
	let parts = items.filter_map( |item| item[ "content" ].as_array() ).flatten();
	parts.filter( |part| part[ "type" ] == "output_text" ).filter_map( |part| part[ "text" ].as_str() ).collect()
}

/// Anything but one of the four words first counts as unsure.
fn verdict_in( text: &str ) -> ( Verdict , String ) {
	let line = text.lines().map( str::trim ).find( |line| !line.is_empty() ).unwrap_or_default();
	let ( word , heard ) = line.split_once( '|' ).unwrap_or( ( line , "" ) );
	let word = word.trim().trim_matches( |c: char| !c.is_ascii_alphabetic() ).to_lowercase().replace( ' ' , "_" );
	let verdict = Verdict::ALL.iter().copied().find( |verdict| verdict.as_str() == word ).unwrap_or( Verdict::Unsure );
	( verdict , heard.trim().trim_matches( '"' ).chars().take( HEARD_CHARS ).collect() )
}

#[cfg( test )]
mod tests {
	use std::io::{ Read , Write };
	use std::net::TcpListener;
	use std::sync::mpsc;

	use super::*;

	const KEY: &str = "sk-test-0123456789abcdefghij";

	/// A provider that gives these answers, one for each request, and tells what it was sent.
	fn provider( answers: Vec<( u16 , Value )> ) -> ( Hosts , mpsc::Receiver<String> ) {
		let listener = TcpListener::bind( "127.0.0.1:0" ).unwrap();
		let at = format!( "http://{}" , listener.local_addr().unwrap() );
		let ( tell , told ) = mpsc::channel();
		std::thread::spawn( move || {
			for ( status , body ) in answers {
				let ( mut stream , _ ) = listener.accept().unwrap();
				let mut got = Vec::new();
				let mut part = [ 0; 4096 ];
				loop {
					let count = stream.read( &mut part ).unwrap();
					got.extend_from_slice( &part[ .. count ] );
					let text = String::from_utf8_lossy( &got ).to_string();
					let Some( ( head , rest ) ) = text.split_once( "\r\n\r\n" ) else { continue };
					let length = head.lines().find_map( |line| line.to_lowercase().strip_prefix( "content-length: " ).and_then( |n| n.parse::<usize>().ok() ) );
					if rest.len() >= length.unwrap_or( 0 ) || count == 0 {
						break;
					}
				}
				tell.send( String::from_utf8_lossy( &got ).to_string() ).unwrap();
				let body = body.to_string();
				write!( stream , "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}" , body.len() ).unwrap();
			}
		} );
		( Hosts { openai: at.clone() , gemini: at } , told )
	}

	#[tokio::test]
	async fn an_openai_call_starts_with_one_request() {
		let ( hosts , told ) = provider( vec![ ( 201 , json!( { "session": { "id": "s" } , "transport": { "type": "webrtc" , "sdp": "v=0 answer" } } ) ) ] );
		assert_eq!( start( &hosts , Provider::OpenAi , KEY , "Be kind." , "v=0 offer" ).await.unwrap() , "v=0 answer" );
		let sent = told.recv().unwrap();
		assert!( sent.starts_with( "POST /v1/live/sessions " ) && sent.contains( &format!( "Bearer {KEY}" ) ) , "{sent}" );
		assert!( sent.contains( "v=0 offer" ) && sent.contains( "Be kind." ) && sent.contains( "\"store\":false" ) );
	}

	#[tokio::test]
	async fn a_gemini_call_starts_with_three() {
		let ( hosts , told ) = provider( vec![ ( 200 , json!( { "id": "abc-1" } ) ) , ( 200 , json!( { "auth_token": "to/ken" } ) ) , ( 200 , json!( { "answer_sdp": "v=0 answer" } ) ) ] );
		assert_eq!( start( &hosts , Provider::Gemini , KEY , "Be kind." , "v=0 offer" ).await.unwrap() , "v=0 answer" );
		let sent: Vec<String> = told.iter().take( 3 ).collect();
		assert!( sent[ 0 ].contains( "what_now" ) && sent[ 0 ].contains( "Be kind." ) );
		assert!( sent[ 1 ].starts_with( "POST /v1beta/interactions/abc-1/auth_tokens " ) );
		assert!( sent[ 2 ].starts_with( "POST /v1beta/interactions/abc-1:webrtc?auth_token=to%2Fken " ) , "{}" , sent[ 2 ] );
	}

	#[tokio::test]
	async fn a_refused_key_is_said_without_the_providers_words() {
		let leak = json!( { "error": { "message": format!( "Incorrect API key provided: {KEY}" ) } } );
		let ( hosts , _told ) = provider( vec![ ( 401 , leak.clone() ) , ( 401 , leak ) , ( 500 , json!( {} ) ) , ( 400 , json!( { "reason": "API_KEY_INVALID" } ) ) ] );
		let err = start( &hosts , Provider::OpenAi , KEY , "" , "v=0" ).await.unwrap_err().to_string();
		assert_eq!( err , "OpenAI refused the key" );
		assert!( knows( &hosts , Provider::OpenAi , KEY ).await.is_err() );
		// A provider that is down does not say that the key is wrong.
		assert!( !knows( &hosts , Provider::OpenAi , KEY ).await.unwrap() );
		assert!( knows( &hosts , Provider::Gemini , KEY ).await.is_err() );
		let nobody = Hosts { openai: "http://127.0.0.1:1".into() , gemini: String::new() };
		assert!( start( &nobody , Provider::OpenAi , KEY , "" , "v=0" ).await.unwrap_err().to_string().contains( "did not answer" ) );
	}

	#[tokio::test]
	async fn a_clip_is_listened_to_with_the_question_and_the_examples() {
		let ( hosts , told ) = provider( vec![ ( 200 , json!( { "output": [ { "type": "reasoning" } , { "content": [ { "type": "output_text" , "text": "yes | no no no YES no" } ] } ] } ) ) ] );
		let examples = [ ( Verdict::NotAnAnswer , vec![ 1 , 2 , 3 ] ) ];
		let about = About { player: "Bee" , question: "Want to roll?" , means_yes: "buh" , means_no: "" , early: false , examples: &examples };
		let ( verdict , heard ) = listen( &hosts , KEY , &about , b"wav" ).await.unwrap();
		assert_eq!( ( verdict , heard.as_str() ) , ( Verdict::Yes , "no no no YES no" ) );
		let sent = told.recv().unwrap();
		for part in [ "Want to roll?" , "buh" , "Bee" , "not_an_answer" , "data:audio/wav;base64,AQID" , LISTENER_MODEL ] {
			assert!( sent.contains( part ) , "{part}" );
		}
	}

	#[test]
	fn only_a_plain_answer_counts() {
		for ( text , verdict ) in [
			( "yes | yes" , Verdict::Yes ),
			( "\n**No** | nuh" , Verdict::No ),
			( "not_an_answer | no no no" , Verdict::NotAnAnswer ),
			( "Not an answer." , Verdict::NotAnAnswer ),
			( "unsure | mm" , Verdict::Unsure ),
			( "Yes, probably, but it could be a repeat" , Verdict::Unsure ),
			( "" , Verdict::Unsure ),
		] {
			assert_eq!( verdict_in( text ).0 , verdict , "{text}" );
		}
	}

	#[test]
	fn an_id_cannot_change_the_address() {
		assert!( is_plain( "abc_1-2.3" ) );
		for bad in [ "" , "a/b" , "a?b" , "a:b" , "../x y" ] {
			assert!( !is_plain( bad ) , "{bad}" );
		}
	}
}
