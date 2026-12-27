//! Plays computer players against each other with nobody watching, to see how
//! long games last and whether a seat or level has an edge, and to check after
//! every move that the rules hold together. Run it with scripts/arena.sh.

use super::board::signs_for;
use super::dice::{ Dice , SeededDice };
use super::{ DEFAULT_CLOSING , LEVELS , MAX_PLAYERS , MIN_PLAYERS , Park , Phase , Rules , SeatInfo , State , apply , bot_next };

/// A game longer than this does not end.
const MOVE_LIMIT: u64 = 2_000;

/// What must be true between any two moves.
pub fn check( state: &State ) -> Result<() , String> {
	let held: i64 = state.players.iter().map( |player| i64::from( player.cash ) ).sum();
	if held + i64::from( state.well ) != state.issued {
		return Err( format!( "{held} held and {} in the well, but {} issued" , state.well , state.issued ) );
	}
	if state.rules == Rules::Standard && state.well != 0 {
		return Err( format!( "{} in the well, which the standard rules never fill" , state.well ) );
	}
	let signs = signs_for( state.players.len() );
	for ( seat , player ) in state.players.iter().enumerate() {
		let up = state.owners.iter().filter( |owner| **owner == Some( seat ) ).count() as u32;
		if up + player.signs != signs {
			return Err( format!( "seat {seat} has {up} signs up and {} left of {signs}" , player.signs ) );
		}
		if player.cash == 0 && state.phase != Phase::Finished {
			return Err( format!( "seat {seat} has no money and the game goes on" ) );
		}
	}
	let mut cards: Vec<usize> = state.deck.iter().chain( &state.used ).copied().collect();
	cards.sort_unstable();
	if cards != ( 0..state.park.cards().len() ).collect::<Vec<_>>() {
		return Err( "a card is missing or twice in the deck".into() );
	}
	if ( state.phase == Phase::Choose ) != ( state.choices.len() > 1 ) {
		return Err( "the choices do not fit the phase".into() );
	}
	if state.phase == Phase::Finished && state.winners.is_empty() {
		return Err( "nobody won".into() );
	}
	Ok( () )
}

pub struct Played {
	pub state: State,
	pub moves: u64,
	pub first: usize,
	pub choices: u64,
}

/// Plays one game to its end.
pub fn play( levels: &[ &str ] , seed: u64 , closing: u32 , park: Park , rules: Rules ) -> Result<Played , String> {
	let mut dice = SeededDice( seed.wrapping_mul( 0xd134_2543_de82_ef95 ) );
	let seats: Vec<SeatInfo> = levels
		.iter()
		.enumerate()
		.map( |( at , level )| SeatInfo {
			user_id: at as u64 + 1,
			name: level.to_string(),
			character: String::new(),
			bot: true,
			level: level.to_string(),
		} )
		.collect();
	let mut state = State::new( &mut dice as &mut dyn Dice , &seats , closing , park , rules );
	let ( first , mut moves , mut choices ) = ( state.turn , 0 , 0 );
	while state.phase != Phase::Finished {
		check( &state ).map_err( |fault| format!( "seed {seed}, version {}: {fault}" , state.version ) )?;
		if moves == MOVE_LIMIT {
			return Err( format!( "seed {seed}: the game does not end" ) );
		}
		let ( seat , action ) = bot_next( &state ).ok_or( "no bot has a move" )?;
		choices += u64::from( state.phase == Phase::Choose );
		apply( &mut state , &mut dice , seat , action ).map_err( |err| format!( "seed {seed}: {err}" ) )?;
		moves += 1;
	}
	check( &state ).map_err( |fault| format!( "seed {seed}, at the end: {fault}" ) )?;
	Ok( Played { state , moves , first , choices } )
}

/// The `arena` command: prints a report for each set of rules, park and table size.
pub fn run( games: u64 ) -> Result<() , String> {
	let reports: Vec<Result<String , String>> = std::thread::scope( |scope| {
		let tables: Vec<_> =
			[ Rules::Standard , Rules::Classic ]
				.into_iter()
				.flat_map( |rules| [ Park::Amusement , Park::Clover ].map( |park| ( rules , park ) ) )
				.flat_map( |( rules , park )| ( MIN_PLAYERS..=MAX_PLAYERS ).map( move |count| ( rules , park , count ) ) )
				.map( |( rules , park , count )| scope.spawn( move || report( rules , park , count , games ) ) )
				.collect();
		tables.into_iter().map( |table| table.join().expect( "the arena stopped" ) ).collect()
	} );
	for report in reports {
		println!( "{}" , report? );
	}
	Ok( () )
}

fn report( rules: Rules , park: Park , count: usize , games: u64 ) -> Result<String , String> {
	let ( mut lengths , mut choices , mut ties , mut closed ) = ( Vec::new() , 0 , 0 , 0 );
	let mut by_order = vec![ 0.0; count ];
	let ( mut wins , mut sat ) = ( [ 0.0; 3 ] , [ 0.0; 3 ] );
	for seed in 0..games {
		let level = |seat: usize| ( seat + seed as usize ) % LEVELS.len();
		let levels: Vec<&str> = ( 0..count ).map( |seat| LEVELS[ level( seat ) ] ).collect();
		let played = play( &levels , seed , DEFAULT_CLOSING , park , rules )?;
		lengths.push( played.moves );
		choices += played.choices;
		closed += u64::from( played.state.log.iter().any( |line| line.kind == "closing" ) );
		ties += u64::from( played.state.winners.len() > 1 );
		let share = 1.0 / played.state.winners.len() as f64;
		for seat in 0..count {
			sat[ level( seat ) ] += 1.0;
		}
		for seat in played.state.winners {
			by_order[ ( seat + count - played.first ) % count ] += share;
			wins[ level( seat ) ] += share;
		}
	}
	lengths.sort_unstable();
	let at = |part: f64| lengths[ ( ( lengths.len() - 1 ) as f64 * part ) as usize ];
	let percent = |part: f64 , whole: f64| format!( "{:.1}%" , 100.0 * part / whole );
	let total = games as f64;
	let order: Vec<String> = by_order.iter().map( |won| percent( *won , total ) ).collect();
	let levels: Vec<String> =
		( 0..3 ).map( |at| format!( "{} {}" , LEVELS[ at ] , percent( wins[ at ] , sat[ at ] ) ) ).collect();
	Ok( format!(
		"{rules:?} rules, {park:?}, {count} players, {games} games\n  moves: half end by {}, 90% by {}, 99% by {}; ended by closing time {}\n  \
		 choices a game: {:.2}; ties: {}\n  wins by turn order: {}\n  wins by level: {}",
		at( 0.5 ),
		at( 0.9 ),
		at( 0.99 ),
		percent( closed as f64 , total ),
		choices as f64 / total,
		percent( ties as f64 , total ),
		order.join( " " ),
		levels.join( ", " ),
	) )
}
