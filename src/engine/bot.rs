//! Computer players. The only choice in the game is where a free stall goes,
//! so that is all the levels differ in.

use super::board::Kind;
use super::dice::{ Dice , SeededDice };
use super::moves::Action;
use super::state::{ Phase , State };

pub const LEVELS: [ &str; 3 ] = [ "easy" , "normal" , "hard" ];

pub fn valid_level( level: &str ) -> bool {
	LEVELS.contains( &level )
}

/// The move the computer has to make now, if the seat on turn is its. Asked
/// again about the same version it answers the same.
pub fn bot_next( state: &State ) -> Option<( usize , Action )> {
	let seat = state.turn;
	if !state.is_computer( seat ) || !state.fits() {
		return None;
	}
	match state.phase {
		Phase::Finished => None,
		Phase::Roll => Some( ( seat , Action::Roll ) ),
		Phase::Choose => Some( ( seat , Action::Place( choose( state , seat ) ) ) ),
		Phase::Buy => Some( ( seat , Action::Buy( true ) ) ),
	}
}

fn choose( state: &State , seat: usize ) -> usize {
	let random = SeededDice( state.seed ^ state.version ).below( state.choices.len() );
	let player = &state.players[ seat ];
	match player.level.as_str() {
		"easy" if player.bot => state.choices[ random ],
		// Against the better placed rival: the one with more money.
		"normal" if player.bot => best( state , random , |at| rival_cash( state , at ) ),
		_ => ranked( state )[ 0 ],
	}
}

/// Where a free stall may go, the best place first.
pub fn ranked( state: &State ) -> Vec<usize> {
	let count = state.choices.len();
	let random = SeededDice( state.seed ^ state.version ).below( count );
	let mut places: Vec<usize> = ( 0..count ).map( |step| state.choices[ ( random + step ) % count ] ).collect();
	let worth = |at: usize| rival_cash( state , at ) * 4 + reach( state , state.turn , at );
	places.sort_by_key( |at| std::cmp::Reverse( worth( *at ) ) );
	places
}

/// The choice worth most; ties go to a random one.
fn best( state: &State , random: usize , worth: impl Fn( usize ) -> u32 ) -> usize {
	let count = state.choices.len();
	( 0..count )
		.map( |step| state.choices[ ( random + step ) % count ] )
		.reduce( |best , at| if worth( at ) > worth( best ) { at } else { best } )
		.expect( "a choice" )
}

fn rival_cash( state: &State , at: usize ) -> u32 {
	state.owners[ at ].map_or( 0 , |rival| state.players[ rival ].cash )
}

/// How many rivals could land on `at` with their next roll, less the chance of
/// buying its empty twin with one's own.
fn reach( state: &State , seat: usize , at: usize ) -> u32 {
	let around = state.park.spaces().len();
	let within = |from: usize , to: usize| ( 1..=6 ).contains( &( ( to + around - from ) % around ) );
	let rivals = ( 0..state.players.len() )
		.filter( |other| *other != seat && within( state.players[ *other ].at , at ) )
		.count() as u32;
	let twin = match state.park.spaces()[ at ].kind {
		Kind::Stall { group , .. } => state.park.pair( group ).into_iter().find( |other| *other != at ),
		_ => None,
	};
	let buys_twin = twin.is_some_and( |twin| {
		state.owners[ twin ].is_none() && within( state.players[ seat ].at , twin ) && state.players[ seat ].cash > state.park.price( twin )
	} );
	rivals * 2 + u32::from( buys_twin )
}
