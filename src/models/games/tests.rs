use super::*;
use crate::db::Store;
use crate::engine::Phase;
use crate::errors::as_refusal;
use crate::models::credentials::test_support::{ account , store };

fn by( id: u64 ) -> By {
	By::Account { id , key: String::new() }
}

fn new_game( name: &str ) -> NewGame<'_> {
	NewGame { name , max_players: 3 , closing: 100 , park: Park::standard() , rules: Rules::Standard , pace_ms: 2500 , character: None }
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
