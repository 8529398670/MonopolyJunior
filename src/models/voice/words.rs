//! The words of yes or no play, from the `voice` and `log` sections of
//! language.yaml. The page says log lines itself (static/js/words.js) from the
//! same texts.

use serde_json::Value;

use crate::engine::board::Kind;
use crate::engine::{ LogEntry , State };
use crate::language::{ Language , fill };

/// The most wordings one question may have.
const WORDINGS: usize = 5;

/// How many wordings a kind of question has in language.yaml.
pub fn wordings( language: &Language , kind: &str ) -> usize {
	( 1..=WORDINGS ).take_while( |n| !language.get( &format!( "voice.{kind}.ask_{n}" ) ).is_empty() ).count()
}

/// The texts of one choice.
pub struct Asked {
	pub ask: String,
	pub others: Vec<String>,
	pub reason: String,
}

fn name( state: &State , seat: usize ) -> &str {
	state.players.get( seat ).map_or( "" , |player| player.name.as_str() )
}

fn space( state: &State , at: usize ) -> &str {
	state.park.spaces().get( at ).map_or( "" , |space| space.name.as_str() )
}

fn list( language: &Language , names: &[ &str ] ) -> String {
	match names {
		[] => String::new(),
		[ only ] => ( *only ).to_string(),
		[ first @ .. , last ] => format!( "{} {} {last}" , first.join( ", " ) , language.get( "table.and" ) ),
	}
}

/// The question about one move, which is roll, buy or a space for a free stall.
pub fn question( language: &Language , state: &State , kind: &str , at: Option<usize> , wording: usize ) -> Asked {
	let seat = state.turn;
	let here = at.unwrap_or( state.players[ seat ].at );
	let price = state.park.price( here );
	let twin = twin_of( state , here );
	let around = state.park.spaces().len();
	let free = ( 1..=6 ).map( |step| ( here + step ) % around ).find( |at| state.park.price( *at ) > 0 && state.owners[ *at ].is_none() );
	let rival = state.owners[ here ].filter( |owner| *owner != seat );
	let why = match kind {
		"roll" => if free.is_some() { "reason_free" } else { "reason" },
		"buy" if price >= state.players[ seat ].cash => "reason_last",
		"buy" if twin.is_some_and( |twin| state.owners[ twin ] == Some( seat ) ) => "reason_pair",
		"place" if rival.is_some() => "reason_rival",
		_ => "reason",
	};
	let ( price , cash ) = ( price.to_string() , state.players[ seat ].cash.to_string() );
	let params = [
		( "name" , name( state , seat ) ),
		( "space" , space( state , here ) ),
		( "price" , price.as_str() ),
		( "cash" , cash.as_str() ),
		( "free" , free.map_or( "" , |at| space( state , at ) ) ),
		( "twin" , twin.map_or( "" , |at| space( state , at ) ) ),
		( "rival" , rival.map_or( "" , |seat| name( state , seat ) ) ),
	];
	let say = |key: &str| fill( language.get( &format!( "voice.{kind}.{key}" ) ) , &params );
	let count = wordings( language , kind );
	// The next wording first: it is the one for the second ask.
	let others = ( 1..count ).map( |step| ( wording - 1 + step ) % count + 1 );
	Asked { ask: say( &format!( "ask_{wording}" ) ) , others: others.map( |n| say( &format!( "ask_{n}" ) ) ).collect() , reason: say( why ) }
}

fn twin_of( state: &State , at: usize ) -> Option<usize> {
	match state.park.spaces()[ at ].kind {
		Kind::Stall { group , .. } => state.park.pair( group ).into_iter().find( |other| *other != at ),
		_ => None,
	}
}

/// What the game says when it made a move by itself: `roll`, `buy`, `pass` or `place`.
pub fn by_game( language: &Language , state: &State , kind: &str , at: usize ) -> String {
	fill( language.get( &format!( "voice.by_game.{kind}" ) ) , &[ ( "space" , space( state , at ) ) ] )
}

/// What happened, in one line, as the page's own log has it.
pub fn line( language: &Language , entry: &LogEntry , state: &State ) -> String {
	let args = &entry.args;
	let number = |key: &str| args.get( key ).and_then( Value::as_u64 );
	let at = |key: &str| number( key ).map( |at| at as usize );
	let of = |key: &str| number( key ).map( |number| number.to_string() ).unwrap_or_default();
	let place = |key: &str| at( key ).map_or( "" , |at| space( state , at ) );
	let person = |key: &str| at( key ).map_or( "" , |seat| name( state , seat ) );
	let winners: Vec<&str> = args[ "winners" ]
		.as_array()
		.map( |seats| seats.iter().filter_map( Value::as_u64 ).map( |seat| name( state , seat as usize ) ).collect() )
		.unwrap_or_default();
	let key = match entry.kind.as_str() {
		"moved" if args[ "carried" ] == true => "carried",
		"paid_rent" if args[ "double" ] == true => "paid_double",
		"card" if at( "go_to" ).is_some() => "card_go",
		"card" => "card_stall",
		"free_stall" if at( "replaced" ).is_some() => "free_stall_replaced",
		"well" if number( "amount" ).unwrap_or( 0 ) == 0 => "well_empty",
		"finished" if winners.len() > 1 => "finished_tie",
		kind => kind,
	};
	let pair = number( "free_stall" ).map( |group| state.park.pair( group as u8 ).map( |at| space( state , at ) ) );
	let well = state.park.spaces().iter().find( |space| space.kind == Kind::Well ).map_or( "" , |space| space.name.as_str() );
	fill(
		language.get( &format!( "log.{key}" ) ),
		&[
			( "name" , entry.seat.map_or( "" , |seat| name( state , seat ) ) ),
			( "die" , &of( "die" ) ),
			( "well_name" , well ),
			( "amount" , &of( "amount" ) ),
			( "space" , place( "space" ) ),
			( "to" , if entry.kind == "moved" { place( "to" ) } else { person( "to" ) } ),
			( "by" , args[ "by" ].as_str().unwrap_or( "" ) ),
			( "was" , args[ "was" ].as_str().unwrap_or( "" ) ),
			( "rounds" , &of( "rounds" ) ),
			( "cash" , &of( "cash" ) ),
			( "pair" , &pair.map_or( String::new() , |pair| list( language , &pair ) ) ),
			( "target" , place( "go_to" ) ),
			( "rival" , person( "replaced" ) ),
			( "winners" , &list( language , &winners ) ),
		],
	)
}

/// The lines after version `since` that are worth hearing.
pub fn happened( language: &Language , state: &State , since: u64 ) -> String {
	let is_heard = |entry: &&LogEntry| {
		entry.v > since
			&& match entry.kind.as_str() {
				"moved" => entry.args[ "carried" ] == true,
				"pocket_money" => entry.seat == Some( state.turn ),
				"started" | "auto_on" | "auto_off" | "no_signs" => false,
				_ => true,
			}
	};
	state.log.iter().filter( is_heard ).map( |entry| line( language , entry , state ) ).collect::<Vec<_>>().join( " " )
}
