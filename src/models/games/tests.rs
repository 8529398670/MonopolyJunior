use super::*;
use crate::db::Store;
use crate::engine::Phase;
use crate::errors::as_refusal;
use crate::models::credentials::test_support::{ account , store };

fn by( id: u64 ) -> By {
	By::Account { id , key: String::new() }
}

fn new_game( name: &str ) -> NewGame<'_> {
	NewGame { name , max_players: 3 , closing: 100 , park: Park::standard() , rules: Rules::Standard , pace_ms: 2500 , ask_buy: false , practice: false , character: None }
}

fn status_of<T: std::fmt::Debug>( result: Result<T> ) -> u16 {
	as_refusal( &result.unwrap_err() ).expect( "a refusal" ).status
}

/// A game between Ann and Bob, started.
fn started( store: &Store , ann: u64 , bob: u64 ) -> Game {
	store
		.write( |tx| {
			let game = create( tx , ann , new_game( "Tea" ) )?;
			join( tx , &game.id , bob , None )?;
			start( tx , &game.id , &by( ann ) )
		} )
		.unwrap()
}

fn on_turn( game: &Game ) -> u64 {
	game.seats[ game.state.as_ref().unwrap().turn ].user_id
}

fn any_action( game: &Game ) -> Action {
	let state = game.state.as_ref().unwrap();
	if state.phase == Phase::Choose { Action::Place( state.choices[ 0 ] ) } else { Action::Roll }
}

#[test]
fn a_lobby_fills_and_only_its_host_starts_it() {
	let ( _folder , store ) = store();
	let [ ann , bob , cat , dan ] = [ "Ann" , "Bob" , "Cat" , "Dan" ].map( |name| account( &store , name , Role::User ).id );
	let id = store.write( |tx| create( tx , ann , new_game( "Tea" ) ) ).unwrap().id;
	assert_eq!( status_of( store.write( |tx| start( tx , &id , &by( ann ) ) ) ) , 409 );
	assert_eq!( status_of( store.write( |tx| join( tx , &id , bob , Some( "snail" ) ) ) ) , 409 );
	store.write( |tx| join( tx , &id , bob , Some( "newt" ) ) ).unwrap();
	assert_eq!( status_of( store.write( |tx| add_bot( tx , &id , &by( bob ) , "easy" ) ) ) , 403 );
	assert_eq!( status_of( store.write( |tx| start( tx , &id , &by( bob ) ) ) ) , 403 );
	store.write( |tx| join( tx , &id , cat , None ) ).unwrap();
	assert_eq!( status_of( store.write( |tx| join( tx , &id , dan , None ) ) ) , 409 );
	let game = store.write( |tx| start( tx , &id , &by( ann ) ) ).unwrap();
	assert_eq!( ( game.status , game.version() ) , ( Status::Playing , 1 ) );
	assert_eq!( status_of( store.write( |tx| leave( tx , &id , bob ) ) ) , 409 );
}

#[test]
fn the_last_person_to_leave_takes_the_table_along() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let id = store.write( |tx| create( tx , ann , new_game( "Tea" ) ) ).unwrap().id;
	store.write( |tx| add_bot( tx , &id , &by( ann ) , "hard" ) ).unwrap();
	store.write( |tx| join( tx , &id , bob , None ) ).unwrap();
	let game = store.write( |tx| leave( tx , &id , ann ) ).unwrap().unwrap();
	assert_eq!( game.host_id , bob );
	assert!( store.write( |tx| leave( tx , &id , bob ) ).unwrap().is_none() );
	assert_eq!( status_of( store.read( |tx| get( tx , &id ) ) ) , 404 );
}

#[test]
fn a_second_press_does_not_roll_twice() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let game = started( &store , ann , bob );
	let mover = on_turn( &game );
	let other = if mover == ann { bob } else { ann };
	assert_eq!( status_of( store.write( |tx| play( tx , &game.id , other , 1 , Action::Roll ) ) ) , 409 );
	store.write( |tx| play( tx , &game.id , mover , 1 , Action::Roll ) ).unwrap();
	assert_eq!( status_of( store.write( |tx| play( tx , &game.id , mover , 1 , Action::Roll ) ) ) , 409 );
	assert_eq!( store.read( |tx| get( tx , &game.id ) ).unwrap().version() , 2 );
}

#[test]
fn undo_and_redo_walk_the_moves() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let mut game = started( &store , ann , bob );
	let mut boards = vec![ game.state.clone().unwrap().owners ];
	for _ in 0..5 {
		let ( mover , action , version ) = ( on_turn( &game ) , any_action( &game ) , game.version() );
		game = store.write( |tx| play( tx , &game.id , mover , version , action ) ).unwrap();
		boards.push( game.state.clone().unwrap().owners );
	}
	assert_eq!( status_of( store.write( |tx| undo_move( tx , &game.id , &by( bob ) , "Bob" ) ) ) , 403 );
	for board in boards.iter().rev().skip( 1 ) {
		game = store.write( |tx| undo_move( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap();
		assert_eq!( &game.state.as_ref().unwrap().owners , board );
	}
	assert_eq!( status_of( store.write( |tx| undo_move( tx , &game.id , &by( ann ) , "Ann" ) ) ) , 409 );
	for board in &boards[ 1.. ] {
		game = store.write( |tx| redo_move( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap();
		assert_eq!( &game.state.as_ref().unwrap().owners , board );
	}
	assert!( !game.undo.can_redo() );
	assert_eq!( store.read( |tx| steps( tx , &game.id ) ).unwrap().len() , 1 + 5 + 5 + 5 );
	assert_eq!( store.read( |tx| view_at( tx , &game.id , 1 ) ).unwrap().owners , boards[ 0 ] );
}

#[test]
fn bots_finish_a_game_alone_and_a_rematch_keeps_them() {
	let ( _folder , store ) = store();
	let ann = account( &store , "Ann" , Role::User ).id;
	let id = store
		.write( |tx| {
			let game = create( tx , ann , NewGame { closing: 25 , ..new_game( "Tea" ) } )?;
			add_bot( tx , &game.id , &by( ann ) , "easy" )?;
			start( tx , &game.id , &by( ann ) )?;
			set_auto( tx , &game.id , ann , true )?;
			while bot_step( tx , &game.id )?.is_some() {}
			Ok( game.id )
		} )
		.unwrap();
	let game = store.read( |tx| get( tx , &id ) ).unwrap();
	assert_eq!( game.status , Status::Finished );
	let next = store.write( |tx| play_again( tx , &id , ann ) ).unwrap();
	assert_eq!( ( next.status , next.seats.len() ) , ( Status::Lobby , 2 ) );
	assert_eq!( store.write( |tx| play_again( tx , &id , ann ) ).unwrap().id , next.id );
}

#[test]
fn a_seat_goes_to_a_bot_and_back() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let game = started( &store , ann , bob );
	let game = store.write( |tx| set_seat_bot( tx , &game.id , &by( ann ) , 1 , true , "Ann" ) ).unwrap();
	assert!( game.seat_of( bob ).is_none() && game.state.as_ref().unwrap().players[ 1 ].bot );
	let game = store.write( |tx| set_seat_bot( tx , &game.id , &by( ann ) , 1 , false , "Ann" ) ).unwrap();
	assert_eq!( ( game.seat_of( bob ) , game.state.as_ref().unwrap().seat_of( bob ) ) , ( Some( 1 ) , Some( 1 ) ) );
	assert_eq!( status_of( store.write( |tx| set_seat_bot( tx , &game.id , &by( ann ) , 1 , false , "Ann" ) ) ) , 409 );
}

#[test]
fn a_deleted_table_can_be_put_back() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let game = started( &store , ann , bob );
	assert_eq!( status_of( store.write( |tx| delete( tx , &game.id , &by( bob ) ) ) ) , 403 );
	store.write( |tx| delete( tx , &game.id , &by( ann ) ) ).unwrap();
	assert!( store.read( list ).unwrap().is_empty() );
	assert_eq!( status_of( store.write( |tx| restore( tx , &game.id , &by( bob ) ) ) ) , 403 );
	store.write( |tx| restore( tx , &game.id , &by( ann ) ) ).unwrap();
	assert_eq!( store.read( list ).unwrap().len() , 1 );
	assert_eq!( store.write( purge ).unwrap() , 0 );
}

#[test]
fn messages_belong_to_their_author() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let id = started( &store , ann , bob ).id;
	let sent = store.write( |tx| messages::post( tx , &id , ann , " hello " ) ).unwrap();
	assert_eq!( ( sent.seq , sent.text.as_str() ) , ( 1 , "hello" ) );
	assert_eq!( status_of( store.write( |tx| messages::post( tx , &id , ann , " " ) ) ) , 400 );
	assert_eq!( status_of( store.write( |tx| messages::edit( tx , &id , 1 , bob , "no" ) ) ) , 403 );
	assert!( store.write( |tx| messages::edit( tx , &id , 1 , ann , "hi" ) ).unwrap().edited );
	assert_eq!( status_of( store.write( |tx| messages::delete( tx , &id , 1 , &by( bob ) ) ) ) , 403 );
	store.write( |tx| messages::delete( tx , &id , 1 , &by( ann ) ) ).unwrap();
	assert_eq!( store.read( |tx| messages::list( tx , &id ) ).unwrap()[ 0 ].text , "" );
}

#[test]
fn a_restart_deals_afresh_and_can_be_undone() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let mut game = started( &store , ann , bob );
	for _ in 0..4 {
		let ( mover , action , version ) = ( on_turn( &game ) , any_action( &game ) , game.version() );
		game = store.write( |tx| play( tx , &game.id , mover , version , action ) ).unwrap();
	}
	let old = game.state.clone().unwrap();
	assert_eq!( status_of( store.write( |tx| restart( tx , &game.id , &by( bob ) , "Bob" ) ) ) , 403 );
	let new = store.write( |tx| restart( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap();
	let state = new.state.as_ref().unwrap();
	assert_eq!( ( state.version , state.round , state.phase ) , ( old.version + 1 , 1 , Phase::Roll ) );
	assert!( state.owners.iter().all( Option::is_none ) && state.players.iter().all( |player| player.at == 0 ) );
	let back = store.write( |tx| undo_move( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap();
	assert_eq!( back.state.unwrap().owners , old.owners );
	store.write( |tx| end( tx , &game.id , &by( ann ) ) ).unwrap();
	assert_eq!( store.write( |tx| restart( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap().status , Status::Playing );
	let lobby = store.write( |tx| create( tx , ann , new_game( "New" ) ) ).unwrap().id;
	assert_eq!( status_of( store.write( |tx| restart( tx , &lobby , &by( ann ) , "Ann" ) ) ) , 409 );
}

#[test]
fn a_game_goes_back_to_any_move() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let mut game = started( &store , ann , bob );
	let mut spots = vec![];
	let at = |game: &Game| game.state.as_ref().unwrap().players.iter().map( |player| ( player.at , player.cash ) ).collect::<Vec<_>>();
	spots.push( at( &game ) );
	for _ in 0..5 {
		let ( mover , action , version ) = ( on_turn( &game ) , any_action( &game ) , game.version() );
		game = store.write( |tx| play( tx , &game.id , mover , version , action ) ).unwrap();
		spots.push( at( &game ) );
	}
	let go = |by_id: u64 , version: u64| store.write( |tx| go_back( tx , &game.id , &by( by_id ) , "Ann" , version ) );
	assert_eq!( status_of( go( bob , 2 ) ) , 403 );
	assert_eq!( status_of( go( ann , 99 ) ) , 404 );
	assert_eq!( status_of( go( ann , 6 ) ) , 409 );
	assert_eq!( at( &go( ann , 2 ).unwrap() ) , spots[ 1 ] );
	for spot in &spots[ 2.. ] {
		assert_eq!( &at( &store.write( |tx| redo_move( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap() ) , spot );
	}
	// Version 7 is the going back itself, which is not on the line of moves.
	let there = go( ann , 7 ).unwrap();
	assert_eq!( at( &there ) , spots[ 1 ] );
	assert!( !there.undo.can_redo() );
	assert_eq!( at( &store.write( |tx| undo_move( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap() ) , spots[ 5 ] );
}

#[test]
fn a_host_removes_a_player_from_the_lobby() {
	let ( _folder , store ) = store();
	let [ ann , bob ] = [ "Ann" , "Bob" ].map( |name| account( &store , name , Role::User ).id );
	let id = store.write( |tx| create( tx , ann , new_game( "Tea" ) ) ).unwrap().id;
	store.write( |tx| join( tx , &id , bob , None ) ).unwrap();
	assert_eq!( status_of( store.write( |tx| remove_player( tx , &id , &by( bob ) , ann ) ) ) , 403 );
	assert_eq!( status_of( store.write( |tx| remove_player( tx , &id , &by( ann ) , ann ) ) ) , 409 );
	let game = store.write( |tx| remove_player( tx , &id , &by( ann ) , bob ) ).unwrap();
	assert_eq!( game.seats.len() , 1 );
	assert_eq!( status_of( store.write( |tx| remove_player( tx , &id , &by( ann ) , bob ) ) ) , 404 );
}

#[test]
fn a_watcher_takes_a_bot_seat_when_the_host_agrees() {
	let ( _folder , store ) = store();
	let [ ann , bob , cat ] = [ "Ann" , "Bob" , "Cat" ].map( |name| account( &store , name , Role::User ).id );
	let id = store
		.write( |tx| {
			let game = create( tx , ann , new_game( "Tea" ) )?;
			add_bot( tx , &game.id , &by( ann ) , "easy" )?;
			start( tx , &game.id , &by( ann ) )?;
			Ok( game.id )
		} )
		.unwrap();
	assert_eq!( status_of( store.write( |tx| ask_seat( tx , &id , bob , 0 ) ) ) , 409 );
	store.write( |tx| ask_seat( tx , &id , bob , 1 ) ).unwrap();
	let game = store.write( |tx| ask_seat( tx , &id , cat , 1 ) ).unwrap();
	assert_eq!( game.open_requests().len() , 2 );
	assert_eq!( status_of( store.write( |tx| answer_seat( tx , &id , &by( bob ) , bob , true ) ) ) , 403 );
	let game = store.write( |tx| answer_seat( tx , &id , &by( ann ) , bob , true ) ).unwrap();
	let player = &game.state.as_ref().unwrap().players[ 1 ];
	assert_eq!( ( game.seat_of( bob ) , player.user_id , player.name.as_str() , player.bot ) , ( Some( 1 ) , bob , "Bob" , false ) );
	assert!( game.open_requests().is_empty() );
	// Handed to the computer, the seat is kept for Bob.
	store.write( |tx| set_seat_bot( tx , &id , &by( ann ) , 1 , true , "Ann" ) ).unwrap();
	assert_eq!( status_of( store.write( |tx| ask_seat( tx , &id , cat , 1 ) ) ) , 409 );
	store.write( |tx| ask_seat( tx , &id , bob , 1 ) ).unwrap();
	let game = store.write( |tx| answer_seat( tx , &id , &by( ann ) , bob , false ) ).unwrap();
	assert!( game.seat_of( bob ).is_none() && game.open_requests().is_empty() );
}

mod yes_or_no {
	use super::super::asking::{ Reply , answer , late_answer };
	use super::*;
	use crate::engine::board::Kind;
	use crate::models::voice::style::{ Change , RollNo };
	use crate::models::voice::{ self , Answer , Answerer , Day , Mode };

	/// Ann's turn against a computer, at a table that asks before buying.
	fn table( store: &Store ) -> ( u64 , Game ) {
		let ann = account( store , "Ann" , Role::User ).id;
		let game = store
			.write( |tx| {
				let game = create( tx , ann , NewGame { ask_buy: true , ..new_game( "Tea" ) } )?;
				add_bot( tx , &game.id , &by( ann ) , "easy" )?;
				start( tx , &game.id , &by( ann ) )?;
				set( tx , &game.id , |state| state.turn = 0 )
			} )
			.unwrap();
		( ann , game )
	}

	/// Changes the board behind the rules' back, as one more version.
	fn set( tx: &Tx , id: &str , work: impl FnOnce( &mut State ) ) -> Result<Game> {
		change( tx , id , |game| {
			let state = game.state.as_mut().unwrap();
			let before = state.version;
			work( state );
			state.version += 1;
			game.after_move( before );
			Ok( () )
		} )
	}

	/// Ann stands on a free stall and is asked about it.
	fn at_a_stall( store: &Store , id: &str ) -> ( Game , usize ) {
		let mut stall = 0;
		let game = store
			.write( |tx| {
				set( tx , id , |state| {
					stall = state.park.spaces().iter().position( |space| matches!( space.kind , Kind::Stall { .. } ) ).unwrap();
					state.turn = 0;
					state.players[ 0 ].at = stall;
					state.phase = Phase::Buy;
				} )
			} )
			.unwrap();
		( game , stall )
	}

	fn say( store: &Store , ann: u64 , game: &Game , answered: Answer ) -> Result<Game> {
		let open = game.open_questions( ann , true ).unwrap();
		let by = if answered == Answer::Silence { Answerer::Game } else { Answerer::Player };
		let reply = Reply { version: game.version() , question: &open.moves[ 0 ] , answer: answered , by , ms: None , wording: 1 , heard: "" , prompted: false , how: None , may_default: false };
		store.write( |tx| answer( tx , &game.id , ann , reply ) ).map( |done| done.game )
	}

	fn late( store: &Store , ann: u64 , game: &Game , yes: bool ) -> Result<Game> {
		store.write( |tx| late_answer( tx , &game.id , ann , "Ann" , yes , Answerer::Player , None ) )
	}

	fn today( store: &Store , ann: u64 ) -> Day {
		store.read( |tx| voice::today( tx , ann , &voice::settings( tx , ann )? ) ).unwrap()
	}

	#[test]
	fn a_no_to_rolling_never_rolls_and_the_second_one_pauses() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let version = game.version();
		let game = say( &store , ann , &game , Answer::No ).unwrap();
		assert_eq!( ( game.version() , game.paused , game.open_questions( ann , true ).unwrap().again ) , ( version , false , true ) );
		let game = say( &store , ann , &game , Answer::No ).unwrap();
		assert_eq!( ( game.version() , game.paused ) , ( version , true ) );
		assert!( game.open_questions( ann , true ).is_none() );
		assert_eq!( status_of( store.write( |tx| play( tx , &game.id , ann , version , Action::Roll ) ) ) , 409 );
		let game = store.write( |tx| resume( tx , &game.id , ann ) ).unwrap();
		assert!( !game.open_questions( ann , true ).unwrap().again );
		assert_eq!( say( &store , ann , &game , Answer::Yes ).unwrap().version() , version + 1 );
	}

	#[test]
	fn a_no_to_rolling_can_mean_nothing() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let change = Change { roll_no: Some( RollNo::AskAgain ) , ..Change::default() };
		store.write( |tx| voice::change_settings( tx , ann , |settings , _| settings.set_style( change , Some( &game.id ) ) ) ).unwrap();
		let mut now = game.clone();
		for _ in 0..4 {
			now = say( &store , ann , &now , Answer::No ).unwrap();
			assert!( !now.paused && !now.open_questions( ann , true ).unwrap().again );
		}
		assert_eq!( now.version() , game.version() );
		// It is changed back in the middle of the question.
		store.write( |tx| voice::change_settings( tx , ann , |settings , _| settings.settle_style( false ) ) ).unwrap();
		let now = say( &store , ann , &now , Answer::No ).unwrap();
		assert!( say( &store , ann , &now , Answer::No ).unwrap().paused );
	}

	#[test]
	fn with_no_time_limit_silence_moves_nothing() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		store.write( |tx| voice::change_settings( tx , ann , |settings , _| settings.set_mode( Mode::NoLimit ) ) ).unwrap();
		assert_eq!( status_of( say( &store , ann , &game , Answer::Silence ) ) , 409 );
		assert_eq!( say( &store , ann , &game , Answer::Yes ).unwrap().version() , game.version() + 1 );
	}

	#[test]
	fn after_a_long_silence_the_game_may_play_on() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		store.write( |tx| voice::change_settings( tx , ann , |settings , _| settings.set_mode( Mode::NoLimit ) ) ).unwrap();
		let reply = Reply { version: game.version() , question: "roll" , answer: Answer::Silence , by: Answerer::Game , ms: None , wording: 1 , heard: "" , prompted: false , how: None , may_default: true };
		let done = store.write( |tx| answer( tx , &game.id , ann , reply ) ).unwrap();
		assert_eq!( ( done.game.version() , done.by_game.as_deref() ) , ( game.version() + 1 , Some( "roll" ) ) );
	}

	#[test]
	fn a_practice_table_keeps_no_answers() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let options = Options { practice: Some( true ) , ..Options::default() };
		let game = store.write( |tx| set_options( tx , &game.id , &by( ann ) , options ) ).unwrap();
		say( &store , ann , &game , Answer::Yes ).unwrap();
		assert!( today( &store , ann ).entries.is_empty() );
	}

	#[test]
	fn a_pause_stops_the_computer() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let game = store.write( |tx| set( tx , &game.id , |state| state.turn = 1 ) ).unwrap();
		assert!( game.bot_due() );
		assert!( !store.write( |tx| pause( tx , &game.id , ann ) ).unwrap().bot_due() );
		assert!( store.write( |tx| bot_step( tx , &game.id ) ).unwrap().is_none() );
		assert!( store.write( |tx| resume( tx , &game.id , ann ) ).unwrap().bot_due() );
	}

	#[test]
	fn an_answer_to_an_older_question_is_refused() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		at_a_stall( &store , &game.id );
		assert_eq!( status_of( say( &store , ann , &game , Answer::Yes ) ) , 409 );
		let reply = Reply { version: game.version() + 1 , question: "roll" , answer: Answer::Yes , by: Answerer::Player , ms: None , wording: 1 , heard: "" , prompted: false , how: None , may_default: false };
		assert_eq!( status_of( store.write( |tx| answer( tx , &game.id , ann , reply ) ).map( |done| done.game ) ) , 409 );
		assert!( today( &store , ann ).entries.is_empty() );
	}

	#[test]
	fn a_stall_is_bought_on_yes_and_silence_and_left_on_no() {
		for ( answered , owner ) in [ ( Answer::Yes , Some( 0 ) ) , ( Answer::Silence , Some( 0 ) ) , ( Answer::No , None ) ] {
			let ( _folder , store ) = store();
			let ( ann , game ) = table( &store );
			let ( game , stall ) = at_a_stall( &store , &game.id );
			let game = say( &store , ann , &game , answered ).unwrap();
			assert_eq!( game.state.unwrap().owners[ stall ] , owner );
			assert_eq!( today( &store , ann ).entries.last().unwrap().answer , answered );
		}
	}

	#[test]
	fn silence_does_not_spend_the_last_money() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let ( game , stall ) = at_a_stall( &store , &game.id );
		let game = store
			.write( |tx| set( tx , &game.id , |state| state.players[ 0 ].cash = state.park.price( stall ) ) )
			.unwrap();
		let game = say( &store , ann , &game , Answer::Silence ).unwrap();
		assert_eq!( ( game.status , game.state.unwrap().owners[ stall ] ) , ( Status::Playing , None ) );
	}

	#[test]
	fn a_no_offers_the_other_place_and_a_no_to_both_takes_the_best() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let choose = |state: &mut State| ( state.phase , state.choices ) = ( Phase::Choose , state.park.pair( 0 ).to_vec() );
		let game = store.write( |tx| set( tx , &game.id , choose ) ).unwrap();
		let first = game.open_questions( ann , true ).unwrap();
		assert_eq!( ( first.moves.len() , &first.default ) , ( 2 , &first.moves[ 0 ] ) );
		let game = say( &store , ann , &game , Answer::No ).unwrap();
		let second = game.open_questions( ann , true ).unwrap();
		assert_eq!( second.moves , first.moves[ 1.. ] );
		let game = say( &store , ann , &game , Answer::No ).unwrap();
		let place: usize = first.default.strip_prefix( "place_" ).unwrap().parse().unwrap();
		assert_eq!( game.state.unwrap().owners[ place ] , Some( 0 ) );
	}

	#[test]
	fn a_late_no_goes_back_past_the_computers_moves() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let ( game , stall ) = at_a_stall( &store , &game.id );
		let asked = game.version();
		let game = say( &store , ann , &game , Answer::Silence ).unwrap();
		assert_eq!( game.late_question( ann ) , Some( "buy" ) );
		store.write( |tx| bot_step( tx , &game.id ) ).unwrap();
		let game = late( &store , ann , &game , false ).unwrap();
		let state = game.state.as_ref().unwrap();
		assert_eq!( ( state.owners[ stall ] , state.turn , game.undo.held ) , ( None , 1 , false ) );
		assert_eq!( today( &store , ann ).entries.last().unwrap().answer , Answer::LateNo );
		// One undo takes the changed move back, to the question.
		let game = store.write( |tx| undo_move( tx , &game.id , &by( ann ) , "Ann" ) ).unwrap();
		assert_eq!( game.state.as_ref().unwrap().phase , Phase::Buy );
		assert!( game.version() > asked );
		assert_eq!( status_of( late( &store , ann , &game , false ) ) , 409 );
	}

	#[test]
	fn a_late_answer_that_agrees_or_is_about_a_roll_changes_nothing() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let rolled = say( &store , ann , &game , Answer::Silence ).unwrap();
		assert_eq!( late( &store , ann , &rolled , false ).unwrap().version() , rolled.version() );
		let ( game , _ ) = at_a_stall( &store , &game.id );
		let bought = say( &store , ann , &game , Answer::Silence ).unwrap();
		assert_eq!( late( &store , ann , &bought , true ).unwrap().version() , bought.version() );
		assert_eq!( today( &store , ann ).summary().late , 2 );
	}

	#[test]
	fn a_late_answer_does_not_undo_another_persons_move() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		let ( game , stall ) = at_a_stall( &store , &game.id );
		let game = say( &store , ann , &game , Answer::Silence ).unwrap();
		// Bob takes the computer's seat and rolls.
		let bob = account( &store , "Bob" , Role::User ).id;
		store
			.write( |tx| {
				ask_seat( tx , &game.id , bob , 1 )?;
				answer_seat( tx , &game.id , &by( ann ) , bob , true )?;
				let version = get( tx , &game.id )?.version();
				play( tx , &game.id , bob , version , Action::Roll )
			} )
			.unwrap();
		let game = late( &store , ann , &game , false ).unwrap();
		assert_eq!( game.state.unwrap().owners[ stall ] , Some( 0 ) );
	}

	#[test]
	fn with_rolling_not_asked_about_only_the_default_is_left_and_is_no_silence() {
		let ( _folder , store ) = store();
		let ( ann , game ) = table( &store );
		store.write( |tx| voice::change_settings( tx , ann , |settings , _| settings.ask_roll = false ) ).unwrap();
		let open = game.open_questions( ann , false ).unwrap();
		assert_eq!( ( open.moves.len() , open.default.as_str() ) , ( 0 , "roll" ) );
		let reply = Reply { version: game.version() , question: "roll" , answer: Answer::Silence , by: Answerer::Game , ms: None , wording: 1 , heard: "" , prompted: false , how: None , may_default: false };
		let done = store.write( |tx| answer( tx , &game.id , ann , reply ) ).unwrap();
		assert_eq!( done.game.version() , game.version() + 1 );
		assert!( today( &store , ann ).entries.is_empty() );
	}

	#[test]
	fn a_table_stored_before_yes_or_no_play_opens() {
		let ( _folder , store ) = store();
		let ( _ , game ) = table( &store );
		let mut stored = serde_json::to_value( &game ).unwrap();
		for name in [ "ask_buy" , "practice" , "paused" , "asking" ] {
			stored.as_object_mut().unwrap().remove( name );
		}
		let game: Game = serde_json::from_value( stored ).unwrap();
		assert!( !game.ask_buy && !game.paused );
	}
}
