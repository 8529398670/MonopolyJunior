//! The step that brings the words and the pauses of yes or no play together in
//! one script. Before it they were a question for rolling and a praise in the
//! style, a plan for silences, a wait and a number of asks for the day, and a
//! mode over all of them.
//!
//! The texts are copies of the game's own at that time: this step has to give
//! the same result whatever language.yaml says later.

use serde_json::{ Value , json };

use super::{ Tx , USERS , VOICE_DAYS , VOICE_SETTINGS };
use crate::errors::Result;

const OPENING: [ &str; 2 ] = [ "Hey {name}! Your turn! Do you want to roll? You want to roll the dice, right, {name}?" , "Hey {name}! Your turn! Do you want to roll the dice?" ];
/// The usual time to answer, which a step without a time had.
const USUAL_WAIT: u64 = 6;
/// About how long one line takes to say.
const SPEECH: u64 = 4;
const MOST_REPEATS: u64 = 20;
const MOST_LINES: usize = 8;
const OTHER_MOST: usize = 2_000;

pub( super ) fn up( tx: &Tx ) -> Result<()> {
	for ( key , mut settings ) in tx.entries::<Value>( VOICE_SETTINGS )? {
		bring_together( &mut settings );
		tx.put( VOICE_SETTINGS , key , &settings )?;
	}
	for ( key , mut user ) in tx.entries::<Value>( USERS )? {
		if keep_quiet_note( &mut user ) {
			tx.put( USERS , key , &user )?;
		}
	}
	// The game does not pause by itself any more, so the day has no such event.
	for ( key , mut day ) in tx.entries::<Value>( VOICE_DAYS )? {
		let Some( quiet ) = day.get_mut( "quiet" ).and_then( Value::as_array_mut ) else { continue };
		quiet.retain( |one| one[ "event" ] != "paused" );
		tx.put( VOICE_DAYS , key , &day )?;
	}
	Ok( () )
}

fn text<'a>( of: &'a Value , field: &str ) -> &'a str {
	of[ field ].as_str().unwrap_or_default().trim()
}

/// What a step without words of its own said. A plain voice did not cheer.
fn usual_words( does: &str , is_plain: bool ) -> &'static str {
	match does {
		"check_in" => "I'm still here, {name}! Let's keep playing. Want to roll?",
		"cheer" if !is_plain => "{name}, you can do it! Want to roll? Just say yes, {name}!",
		"again" => OPENING[ usize::from( is_plain ) ],
		_ => "Want to roll the dice? Do you want to roll, {name}?",
	}
}

fn line( roll: &str , stall: &str ) -> Value {
	json!( { "roll": roll , "stall": stall , "wait_seconds": USUAL_WAIT } )
}

fn bring_together( settings: &mut Value ) {
	let Some( fields ) = settings.as_object_mut() else { return };
	let plan = fields.remove( "silence" ).unwrap_or_default();
	let mode = fields.remove( "mode" ).unwrap_or_default();
	for field in [ "mode_until" , "wait_ms" , "asks" , "set_on" ] {
		fields.remove( field );
	}
	let style = fields.get( "style" ).cloned().unwrap_or_default();
	let is_plain = style[ "encouragement" ] == "none" || style[ "style" ] == "ask";

	let own = text( &style , "ask_roll_words" );
	let hello = Some( text( &style , "hello" ) ).filter( |hello| !hello.is_empty() ).unwrap_or( "Hey {name}!" );
	let turn = if hello.to_lowercase().contains( "your turn" ) { "" } else { "Your turn! " };
	let opening = match own {
		"" => OPENING[ usize::from( is_plain ) ].to_string(),
		own if own.contains( "{name}" ) => own.to_string(),
		own => format!( "{hello} {turn}{own}" ),
	};
	let mut lines = vec![ line( &opening , "Hey {name}!" ) ];
	// The old times came before a step, and the new ones come after a line.
	let wait_after = |lines: &mut Vec<Value> , seconds: u64 , adds: bool| {
		let last = &mut lines.last_mut().expect( "there is an opening" )[ "wait_seconds" ];
		let before = if adds { last.as_u64().unwrap_or( 0 ) } else { 0 };
		*last = json!( ( before + seconds ).clamp( 3 , 300 ) );
	};
	let usual = json!( [ { "does": "other_words" } , { "does": "cheer" , "after_seconds": 15 } , { "does": "check_in" , "after_seconds": 20 } ] );
	let steps = plan[ "steps" ].as_array().or( usual.as_array() ).cloned().unwrap_or_default();
	let mut had_note = false;
	for step in &steps {
		wait_after( &mut lines , step[ "after_seconds" ].as_u64().unwrap_or( USUAL_WAIT ) , had_note );
		had_note = step[ "does" ] == "note";
		// One more line than there were steps: a full plan loses its last one.
		if had_note || lines.len() == MOST_LINES {
			continue;
		}
		let words = text( step , "words" );
		lines.push( line( if words.is_empty() { usual_words( text( step , "does" ) , is_plain ) } else { words } , "" ) );
	}
	wait_after( &mut lines , plan[ "repeat_seconds" ].as_u64().unwrap_or( 25 ) , had_note );

	let repeats = if mode != "no_limit" {
		// With a time limit the game played on soon.
		0
	} else if plan[ "long_does" ] == "play_on" {
		let once: u64 = lines.iter().map( |line| line[ "wait_seconds" ].as_u64().unwrap_or( 0 ) + SPEECH ).sum();
		( ( plan[ "long_minutes" ].as_u64().unwrap_or( 5 ) * 60 + once / 2 ) / once ).saturating_sub( 1 ).min( MOST_REPEATS )
	} else {
		MOST_REPEATS
	};
	let heard = if is_plain { "I hear you, {name}! Want to roll?" } else { "I hear you, {name}! Want to roll? You can say yes, {name}!" };
	let script = json!( {
		"lines": lines,
		"repeats": repeats,
		"yes_words": text( &style , "praise" ),
		"heard_words": heard,
		"backup": plan[ "backup" ].as_bool().unwrap_or( true ),
	} );
	fields.insert( "script".into() , script );
}

/// The note about quiet moments goes under the other ones. Says whether there
/// was one that fits.
fn keep_quiet_note( user: &mut Value ) -> bool {
	let quiet = text( &user[ "agent" ][ "notes" ] , "quiet" ).to_string();
	if quiet.is_empty() {
		return false;
	}
	let other = text( &user[ "agent" ][ "notes" ] , "other" );
	let both = format!( "{other}\nIn quiet moments: {quiet}" ).trim().chars().take( OTHER_MOST ).collect::<String>();
	user[ "agent" ][ "notes" ][ "other" ] = json!( both );
	true
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::models::voice::Settings;

	fn brought( mut settings: Value ) -> Settings {
		bring_together( &mut settings );
		serde_json::from_value( settings ).unwrap()
	}

	fn waits( settings: &Settings ) -> Vec<u32> {
		settings.script.as_ref().unwrap().lines.iter().map( |line| line.wait_seconds ).collect()
	}

	#[test]
	fn steps_with_their_own_words_stay_word_for_word() {
		let step = |after: Value , does: &str , words: &str| json!( { "after_seconds": after , "does": does , "words": words } );
		let words = [ "Do you want to roll the dice, {name}? Say yes!" , "You can do it, {name}! Want to roll?" , "I'm right here, {name}! Want to roll?" , "Come on, {name}! Let's roll, okay?" ];
		let settings = brought( json!( {
			"on": true , "ask_roll": true , "talker": "call" , "sync": "board_waits" , "speech": 0 , "mode": "no_limit" , "mode_until": null,
			"style": { "encouragement": "a_lot" , "style": "lead" , "energy": "excited" },
			"silence": {
				"preset": "own" , "repeat_seconds": 25 , "long_minutes": 5 , "long_does": "play_on" , "long_every_seconds": 60 , "hold_seconds": 15 , "backup": true,
				"steps": [ step( Value::Null , "other_words" , words[ 0 ] ) , step( json!( 5 ) , "cheer" , words[ 1 ] ) , step( json!( 10 ) , "check_in" , words[ 2 ] ) , step( json!( 15 ) , "cheer" , words[ 3 ] ) ],
			},
		} ) );
		assert_eq!( waits( &settings ) , [ 6 , 5 , 10 , 15 , 25 ] );
		let script = settings.script.unwrap();
		assert_eq!( script.lines[ 1.. ].iter().map( |line| line.roll.as_str() ).collect::<Vec<_>>() , words );
		assert_eq!( ( script.lines[ 0 ].roll.as_str() , script.repeats ) , ( OPENING[ 0 ] , 3 ) );
		assert!( settings.on && settings.ask_roll );
	}

	#[test]
	fn every_mode_opens_and_only_an_open_question_repeats() {
		for ( mode , repeats ) in [ ( json!( "usual" ) , 0 ) , ( json!( "more_time" ) , 0 ) , ( json!( "one_ask" ) , 0 ) , ( json!( "easy" ) , 0 ) , ( Value::Null , 0 ) , ( json!( "no_limit" ) , 20 ) ] {
			let settings = brought( json!( { "on": true , "mode": mode } ) );
			assert_eq!( waits( &settings ) , [ 6 , 15 , 20 , 25 ] );
			assert_eq!( settings.script.unwrap().repeats , repeats );
		}
	}

	#[test]
	fn a_note_gives_its_time_to_the_line_before_and_a_full_plan_fits() {
		let steps = json!( [ { "after_seconds": 9 , "does": "note" , "words": "" } , { "after_seconds": 7 , "does": "cheer" , "words": "" } ] );
		let settings = brought( json!( { "silence": { "steps": steps , "repeat_seconds": 30 } } ) );
		assert_eq!( waits( &settings ) , [ 16 , 30 ] );
		let full = json!( vec![ json!( { "after_seconds": 9 , "does": "again" , "words": "" } ); 8 ] );
		assert_eq!( waits( &brought( json!( { "silence": { "steps": full , "repeat_seconds": 30 } } ) ) ).len() , MOST_LINES );
	}

	#[test]
	fn a_plain_voice_is_not_made_to_cheer() {
		let settings = brought( json!( { "style": { "encouragement": "none" , "praise": "Super!" , "ask_roll_words": "Shall we roll?" , "hello": "Hi, it's your turn!" } } ) );
		let script = settings.script.unwrap();
		assert_eq!( ( script.lines[ 0 ].roll.as_str() , script.yes_words.as_str() ) , ( "Hi, it's your turn! Shall we roll?" , "Super!" ) );
		assert!( script.lines.iter().all( |line| !line.roll.to_lowercase().contains( "say yes" ) ) && !script.heard_words.contains( "say yes" ) );
	}

	#[test]
	fn the_quiet_note_is_kept_with_the_others() {
		let mut user = json!( { "agent": { "notes": { "other": "Tea first." , "quiet": "Talk about trams." } } } );
		assert!( keep_quiet_note( &mut user ) );
		assert_eq!( user[ "agent" ][ "notes" ][ "other" ] , "Tea first.\nIn quiet moments: Talk about trams." );
		assert!( !keep_quiet_note( &mut json!( { "agent": { "notes": { "quiet": "" } } } ) ) && !keep_quiet_note( &mut json!( { "id": 1 } ) ) );
	}
}
