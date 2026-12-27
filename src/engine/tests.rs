use super::board::{ Card , Kind , START_MONEY };
use super::dice::Dice;
use super::*;

/// Dice that roll what they are told.
struct Fixed( Vec<usize> );

impl Dice for Fixed {
	fn next_u64( &mut self ) -> u64 {
		0
	}

	fn below( &mut self , _limit: usize ) -> usize {
		self.0.remove( 0 ) - 1
	}
}

fn amusement() -> Park {
	Park::parse( "default" ).unwrap()
}

fn clover() -> Park {
	Park::parse( "clover" ).unwrap()
}

/// A game by the classic rules, which the tests of the well need.
fn game( players: usize ) -> State {
	game_by( Rules::Classic , players )
}

fn game_by( rules: Rules , players: usize ) -> State {
	let seats: Vec<SeatInfo> = ( 0..players )
		.map( |at| SeatInfo {
			user_id: at as u64 + 1,
			name: format!( "P{at}" ),
			character: String::new(),
			bot: false,
			level: String::new(),
		} )
		.collect();
	let mut state = State::new( &mut dice::SeededDice( 7 ) , &seats , 0 , clover() , rules );
	( state.turn , state.first ) = ( 0 , 0 );
	state
}

fn roll( state: &mut State , die: usize ) {
	let seat = state.turn;
	apply( state , &mut Fixed( vec![ die ] ) , seat , Action::Roll ).unwrap();
	arena::check( state ).unwrap();
}

/// Gives `seat` a stall as if it had been free.
fn give( state: &mut State , seat: usize , at: usize ) {
	state.owners[ at ] = Some( seat );
	state.players[ seat ].signs -= 1;
}

/// Puts `card` on top of the deck.
fn stack( state: &mut State , card: Card ) {
	let at = state.deck.iter().position( |at| state.park.cards()[ *at ] == card ).unwrap();
	let card = state.deck.remove( at );
	state.deck.push( card );
}

fn set_cash( state: &mut State , seat: usize , cash: u32 ) {
	state.issued += i64::from( cash ) - i64::from( state.players[ seat ].cash );
	state.players[ seat ].cash = cash;
}

#[test]
fn every_park_is_whole() {
	for ( park , length , groups ) in [ ( clover() , 30 , 7 ) , ( amusement() , 32 , 8 ) , ( Park::standard() , 32 , 8 ) ] {
		let spaces = park.spaces();
		assert_eq!( spaces.len() , length );
		assert_eq!( spaces[ 0 ].kind , Kind::Gate );
		for kind in [ Kind::Gate , Kind::Meadow , Kind::Puddle , Kind::Well ] {
			assert_eq!( spaces.iter().filter( |space| space.kind == kind ).count() , 1 );
		}
		for group in 0..groups {
			let [ a , b ] = park.pair( group );
			assert_eq!( park.price( a ) , park.price( b ) );
		}
		let stalls = spaces.iter().filter( |space| matches!( space.kind , Kind::Stall { .. } ) ).count();
		assert_eq!( stalls , usize::from( groups ) * 2 );
		assert_eq!( park.cards().len() , 24 );
		// A card never sends anyone to another card.
		for card in park.cards() {
			match card {
				Card::GoTo( to ) => assert_ne!( spaces[ *to ].kind , Kind::Surprise ),
				Card::FreeStall( group ) => assert!( *group < groups ),
			}
		}
	}
}

#[test]
fn a_game_stored_before_there_were_choices_goes_on_as_it_was() {
	let mut stored = serde_json::to_value( game( 2 ) ).unwrap();
	for name in [ "park" , "rules" ] {
		stored.as_object_mut().unwrap().remove( name );
	}
	let mut state: State = serde_json::from_value( stored ).unwrap();
	assert_eq!( ( state.park , state.rules ) , ( clover() , Rules::Classic ) );
	roll( &mut state , 1 );
	assert_eq!( state.owners[ 1 ] , Some( 0 ) );
}

#[test]
fn a_game_stored_by_the_old_name_of_the_amusement_park_finds_it() {
	let park: Park = serde_json::from_str( "\"amusement\"" ).unwrap();
	assert_eq!( park , amusement() );
	assert_eq!( serde_json::to_string( &park ).unwrap() , "\"default\"" );
}

#[test]
fn a_game_whose_park_has_changed_stops_until_it_is_restarted() {
	let mut state = game( 2 );
	state.park = Park::standard();
	assert!( apply( &mut state , &mut Fixed( vec![ 1 ] ) , 0 , Action::Roll ).is_err() );
	state.players[ 0 ].bot = true;
	assert_eq!( bot_next( &state ) , None );
	let seats = [ "A" , "B" ].map( |name| SeatInfo { user_id: 1 , name: name.into() , character: String::new() , bot: false , level: String::new() } );
	state.restart( &mut dice::SeededDice( 7 ) , &seats , "A" );
	assert!( state.fits() );
}

#[test]
fn the_amusement_park_goes_around_at_its_own_length() {
	let mut state = game( 2 );
	( state.park , state.owners ) = ( amusement() , vec![ None; 32 ] );
	state.deck = ( 0..24 ).collect();
	state.players[ 0 ].at = 31;
	roll( &mut state , 1 );
	assert_eq!( ( state.players[ 0 ].at , state.players[ 0 ].cash ) , ( 0 , START_MONEY + 2 ) );
	state.players[ 1 ].at = 22;
	roll( &mut state , 3 );
	assert_eq!( ( state.players[ 1 ].at , state.well ) , ( 9 , 3 ) );
}

#[test]
fn an_empty_stall_is_bought_and_a_visit_pays_its_owner() {
	let mut state = game( 2 );
	roll( &mut state , 1 );
	assert_eq!( ( state.owners[ 1 ] , state.players[ 0 ].cash ) , ( Some( 0 ) , START_MONEY - 1 ) );
	roll( &mut state , 1 );
	assert_eq!( ( state.players[ 0 ].cash , state.players[ 1 ].cash ) , ( START_MONEY , START_MONEY - 1 ) );
	assert_eq!( state.turn , 0 );
}

#[test]
fn a_pair_doubles_the_price_of_a_visit() {
	let mut state = game( 2 );
	give( &mut state , 1 , 5 );
	give( &mut state , 1 , 6 );
	roll( &mut state , 5 );
	assert_eq!( state.players[ 0 ].cash , START_MONEY - 4 );
	assert_eq!( state.players[ 1 ].cash , START_MONEY + 4 );
}

#[test]
fn the_gate_pays_once_when_passed_or_landed_on() {
	for ( die , at ) in [ ( 1 , 29 ) , ( 3 , 27 ) ] {
		let mut state = game( 2 );
		state.players[ 0 ].at = at;
		roll( &mut state , die );
		assert_eq!( ( state.players[ 0 ].at , state.players[ 0 ].cash ) , ( 0 , START_MONEY + 2 ) );
	}
}

#[test]
fn a_tram_rolls_again() {
	let mut state = game( 2 );
	roll( &mut state , 4 );
	assert_eq!( ( state.turn , state.phase ) , ( 0 , Phase::Roll ) );
	roll( &mut state , 1 );
	assert_eq!( state.turn , 1 );
}

#[test]
fn shows_and_the_puddle_fill_the_well() {
	let mut state = game( 2 );
	state.players[ 0 ].at = 20;
	roll( &mut state , 2 );
	state.players[ 1 ].at = 20;
	roll( &mut state , 4 );
	// Carried from 24 back to the meadow: not past the gate, so no pocket money.
	assert_eq!( ( state.players[ 1 ].at , state.players[ 1 ].cash ) , ( state.park.meadow() , START_MONEY - 3 ) );
	assert_eq!( state.well , 5 );
	state.players[ 0 ].at = 14;
	roll( &mut state , 1 );
	assert_eq!( ( state.players[ 0 ].cash , state.well ) , ( START_MONEY - 2 + 5 , 0 ) );
}

#[test]
fn by_the_standard_rules_shows_and_the_puddle_pay_the_bank() {
	let mut state = game_by( Rules::Standard , 2 );
	state.players[ 0 ].at = 20;
	roll( &mut state , 2 );
	state.players[ 1 ].at = 20;
	roll( &mut state , 4 );
	assert_eq!( ( state.players[ 1 ].at , state.players[ 1 ].cash ) , ( state.park.meadow() , START_MONEY - 3 ) );
	assert_eq!( ( state.players[ 0 ].cash , state.well ) , ( START_MONEY - 2 , 0 ) );
	// The well is only a place to rest.
	state.players[ 0 ].at = 14;
	roll( &mut state , 1 );
	assert_eq!( ( state.players[ 0 ].cash , state.turn ) , ( START_MONEY - 2 , 1 ) );
}

#[test]
fn by_the_standard_rules_a_stall_one_cannot_afford_is_left_alone() {
	let mut state = game_by( Rules::Standard , 2 );
	set_cash( &mut state , 0 , 1 );
	roll( &mut state , 5 );
	assert_eq!( ( state.phase , state.owners[ 5 ] , state.turn ) , ( Phase::Roll , None , 1 ) );
	assert_eq!( ( state.players[ 0 ].at , state.players[ 0 ].cash ) , ( 5 , 1 ) );
	assert_eq!( state.log.last().unwrap().kind , "too_dear" );

	// A rival's stall still takes the last of it, and ends the game.
	let mut state = game_by( Rules::Standard , 2 );
	give( &mut state , 1 , 5 );
	set_cash( &mut state , 0 , 1 );
	roll( &mut state , 5 );
	assert_eq!( ( state.phase , state.winners.clone() ) , ( Phase::Finished , vec![ 1 ] ) );
}

#[test]
fn a_trip_card_moves_on_and_plays_the_space() {
	let mut state = game( 2 );
	state.players[ 0 ].at = 27;
	stack( &mut state , Card::GoTo( 12 ) );
	roll( &mut state , 1 );
	assert_eq!( state.players[ 0 ].at , 12 );
	assert_eq!( ( state.owners[ 12 ] , state.players[ 0 ].cash ) , ( Some( 0 ) , START_MONEY + 2 - 2 ) );
}

#[test]
fn a_free_stall_goes_on_an_empty_one_of_the_pair() {
	let mut state = game( 2 );
	stack( &mut state , Card::FreeStall( 6 ) );
	roll( &mut state , 2 );
	assert_eq!( ( state.phase , state.choices.clone() , state.turn ) , ( Phase::Choose , vec![ 26 , 29 ] , 0 ) );
	let refused = |state: &mut State , seat , action| apply( state , &mut Fixed( vec![] ) , seat , action ).unwrap_err();
	refused( &mut state , 0 , Action::Roll );
	refused( &mut state , 0 , Action::Place( 5 ) );
	refused( &mut state , 1 , Action::Place( 29 ) );
	apply( &mut state , &mut Fixed( vec![] ) , 0 , Action::Place( 29 ) ).unwrap();
	assert_eq!( ( state.owners[ 29 ] , state.players[ 0 ].cash , state.turn ) , ( Some( 0 ) , START_MONEY , 1 ) );

	// One place left: no question, even beside a rival.
	stack( &mut state , Card::FreeStall( 6 ) );
	roll( &mut state , 2 );
	assert_eq!( ( state.owners[ 26 ] , state.turn ) , ( Some( 1 ) , 0 ) );
}

#[test]
fn a_free_stall_replaces_a_rival_only_in_a_split_pair() {
	let mut state = game( 3 );
	give( &mut state , 1 , 26 );
	give( &mut state , 2 , 29 );
	stack( &mut state , Card::FreeStall( 6 ) );
	roll( &mut state , 2 );
	assert_eq!( state.choices , vec![ 26 , 29 ] );
	apply( &mut state , &mut Fixed( vec![] ) , 0 , Action::Place( 26 ) ).unwrap();
	arena::check( &state ).unwrap();
	assert_eq!( ( state.owners[ 26 ] , state.players[ 1 ].signs ) , ( Some( 0 ) , 10 ) );

	// One's own half stays: the rival's is the only choice.
	let mut state = game( 2 );
	give( &mut state , 0 , 26 );
	give( &mut state , 1 , 29 );
	stack( &mut state , Card::FreeStall( 6 ) );
	roll( &mut state , 2 );
	assert!( state.owns_pair( 0 , 26 ) );
}

#[test]
fn a_free_stall_for_an_owned_pair_is_void_and_draws_again() {
	let mut state = game( 2 );
	give( &mut state , 1 , 26 );
	give( &mut state , 1 , 29 );
	stack( &mut state , Card::GoTo( 15 ) );
	stack( &mut state , Card::FreeStall( 6 ) );
	roll( &mut state , 2 );
	assert!( state.owns_pair( 1 , 26 ) );
	assert_eq!( ( state.players[ 0 ].at , state.used.len() ) , ( 15 , 2 ) );
}

#[test]
fn the_used_cards_are_turned_over_when_the_deck_runs_out() {
	let mut state = game( 2 );
	stack( &mut state , Card::GoTo( 15 ) );
	let last = state.deck.pop().unwrap();
	state.used = std::mem::replace( &mut state.deck , vec![ last ] );
	let next = state.used[ 0 ];
	roll( &mut state , 2 );
	assert!( state.deck.is_empty() );
	state.players[ 1 ].at = 0;
	roll( &mut state , 2 );
	assert!( state.used.contains( &next ) );
}

#[test]
fn without_signs_nothing_is_bought() {
	let mut state = game( 2 );
	for at in [ 3 , 5 , 6 , 10 , 12 , 14 , 16 , 18 , 19 , 21 , 23 , 26 ] {
		give( &mut state , 0 , at );
	}
	roll( &mut state , 1 );
	assert_eq!( ( state.owners[ 1 ] , state.players[ 0 ].cash ) , ( None , START_MONEY ) );
}

#[test]
fn the_game_ends_when_someone_runs_out() {
	// The last coin buys the stall, and ends the game.
	let mut state = game( 3 );
	set_cash( &mut state , 0 , 1 );
	set_cash( &mut state , 2 , 40 );
	roll( &mut state , 1 );
	assert_eq!( ( state.phase , state.owners[ 1 ] ) , ( Phase::Finished , Some( 0 ) ) );
	assert_eq!( state.winners , vec![ 2 ] );
	assert!( apply( &mut state , &mut Fixed( vec![ 1 ] ) , 0 , Action::Roll ).is_err() );

	// Too little to buy: it is all paid, and nothing is bought.
	let mut state = game( 2 );
	set_cash( &mut state , 0 , 1 );
	roll( &mut state , 5 );
	assert_eq!( ( state.phase , state.owners[ 5 ] , state.players[ 0 ].cash ) , ( Phase::Finished , None , 0 ) );

	// Too little to pay a rival: they get what there is.
	let mut state = game( 2 );
	give( &mut state , 1 , 5 );
	set_cash( &mut state , 0 , 1 );
	roll( &mut state , 5 );
	assert_eq!( ( state.phase , state.players[ 1 ].cash ) , ( Phase::Finished , START_MONEY + 1 ) );
}

#[test]
fn a_tie_is_shared() {
	let mut state = game( 3 );
	set_cash( &mut state , 0 , 1 );
	roll( &mut state , 1 );
	assert_eq!( state.winners , vec![ 1 , 2 ] );
}

#[test]
fn the_park_closes_and_the_richest_wins() {
	let mut state = game( 2 );
	state.closing = 2;
	give( &mut state , 1 , 5 );
	for die in [ 5 , 6 , 4 , 3 ] {
		assert_eq!( state.phase , Phase::Roll );
		// Everyone stays near the start, where nothing ends the game early.
		let seat = state.turn;
		state.players[ seat ].at = 0;
		stack( &mut state , Card::GoTo( 15 ) );
		roll( &mut state , if die == 4 { 5 } else { die } );
	}
	assert_eq!( ( state.phase , state.round , state.winners.clone() ) , ( Phase::Finished , 2 , vec![ 1 ] ) );
}

#[test]
fn a_rewind_keeps_the_log_going_and_the_players_as_they_are() {
	let mut state = game( 2 );
	let earlier = state.clone();
	roll( &mut state , 1 );
	state.set_auto( 0 , true );
	let version = state.version;
	state.rewind( earlier , "undo" , "P1" );
	assert_eq!( ( state.owners[ 1 ] , state.players[ 0 ].cash , state.version ) , ( None , START_MONEY , version + 1 ) );
	assert!( state.players[ 0 ].auto );
	assert_eq!( state.log.last().unwrap().kind , "undo" );
}

#[test]
fn bots_play_whole_games_by_the_rules() {
	for seed in 0..400 {
		let count = MIN_PLAYERS + seed as usize % 3;
		let levels = &[ "hard" , "easy" , "normal" , "easy" ][ ..count ];
		for rules in [ Rules::Standard , Rules::Classic ] {
			for park in [ clover() , amusement() , Park::standard() ] {
				arena::play( levels , seed , DEFAULT_CLOSING , park , rules ).unwrap();
			}
		}
	}
}

#[test]
fn a_person_is_asked_before_buying_when_the_table_says_so() {
	let mut state = game( 2 );
	state.ask_buy = true;
	roll( &mut state , 1 );
	assert_eq!( ( state.phase , state.owners[ 1 ] , state.turn ) , ( Phase::Buy , None , 0 ) );
	assert!( view_for( &state , Some( 0 ) ).legal.buy && !view_for( &state , Some( 1 ) ).legal.buy );
	assert!( apply( &mut state , &mut Fixed( vec![ 1 ] ) , 0 , Action::Roll ).is_err() );
	let mut passed = state.clone();
	apply( &mut state , &mut Fixed( vec![] ) , 0 , Action::Buy( true ) ).unwrap();
	assert_eq!( ( state.phase , state.owners[ 1 ] , state.turn ) , ( Phase::Roll , Some( 0 ) , 1 ) );
	arena::check( &state ).unwrap();
	apply( &mut passed , &mut Fixed( vec![] ) , 0 , Action::Buy( false ) ).unwrap();
	assert_eq!( ( passed.phase , passed.owners[ 1 ] , passed.turn ) , ( Phase::Roll , None , 1 ) );
	assert_eq!( passed.players[ 0 ].cash , START_MONEY );
	arena::check( &passed ).unwrap();
	assert!( apply( &mut passed , &mut Fixed( vec![] ) , 1 , Action::Buy( true ) ).is_err() );
}

#[test]
fn a_computer_is_never_asked_before_buying() {
	let mut state = game( 2 );
	state.ask_buy = true;
	state.players[ 0 ].auto = true;
	roll( &mut state , 1 );
	assert_eq!( ( state.phase , state.owners[ 1 ] ) , ( Phase::Roll , Some( 0 ) ) );
	// Autoplay turned on while the question is open answers it.
	let [ at , _ ] = state.park.pair( 1 );
	roll( &mut state , at );
	assert_eq!( state.phase , Phase::Buy );
	state.players[ 1 ].auto = true;
	assert_eq!( bot_next( &state ) , Some( ( 1 , Action::Buy( true ) ) ) );
}

#[test]
fn a_game_stored_before_buying_was_a_choice_buys_at_once() {
	let mut stored = serde_json::to_value( game( 2 ) ).unwrap();
	stored.as_object_mut().unwrap().remove( "ask_buy" );
	let mut state: State = serde_json::from_value( stored ).unwrap();
	roll( &mut state , 1 );
	assert_eq!( state.owners[ 1 ] , Some( 0 ) );
}

#[test]
fn the_places_for_a_free_stall_are_ranked_with_the_computers_pick_first() {
	let mut state = game( 3 );
	let [ a , b ] = state.park.pair( 0 );
	give( &mut state , 1 , a );
	give( &mut state , 2 , b );
	set_cash( &mut state , 2 , 40 );
	( state.phase , state.choices ) = ( Phase::Choose , vec![ a , b ] );
	assert_eq!( ranked( &state ) , vec![ b , a ] );
	state.players[ 0 ].auto = true;
	assert_eq!( bot_next( &state ) , Some( ( 0 , Action::Place( b ) ) ) );
}
