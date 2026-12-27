use macros::{ route , schema };
use serde_json::{ Map , Value , json };

use super::paging::Page;
use crate::db::Tx;
use crate::engine::board::{ self , Kind as SpaceKind , Scenery };
use crate::engine::{ Action , Park , Rules , StallView , State , View , view_for };
use crate::errors::{ Result , invalid_field };
use crate::http::Ctx;
use crate::logs::Kind;
use crate::models::games::{ self , Game , NewGame , Options , Seat , SeatRequest , Status , Step };
use crate::models::voice::words;
use crate::tables;
use crate::time::Time;

/// A table, without its board.
#[schema( name = "Game" )]
pub struct GameRow {
	pub id: String,
	pub name: String,
	/// The account that opened the table and may change it.
	pub host_id: u64,
	pub max_players: usize,
	pub status: Status,
	pub seats: Vec<Seat>,
	/// The park closes after this many rounds and the richest player wins; 0 never closes.
	pub closing: u32,
	/// The park it is played in; get_board has its spaces.
	pub park: Park,
	/// The rules it is played by: standard (2006) or classic (1990).
	pub rules: Rules,
	/// How long each move stays up before a computer player's next, in milliseconds.
	pub pace_ms: u32,
	/// Whether everyone seated may undo, not only the host.
	pub undo_all: bool,
	/// Whether people are asked before a stall is bought.
	pub ask_buy: bool,
	/// A practice table: its yes or no answers are not kept.
	pub practice: bool,
	/// Whether the game is paused: nobody can move until someone resumes.
	pub paused: bool,
	/// Whether you may undo and redo here.
	pub may_undo: bool,
	pub can_undo: bool,
	pub can_redo: bool,
	/// Whether the computer players wait after an undo, until someone moves or resumes.
	pub held: bool,
	/// People asking to take a computer player's seat; the host answers with answer_seat_request.
	pub requests: Vec<SeatRequest>,
	/// The table made by "play again", once there is one.
	pub next_id: Option<String>,
	/// Goes up with every change to the table.
	pub rev: u64,
	pub created_at: Time,
	pub updated_at: Time,
}

fn row( game: &Game , user_id: u64 ) -> GameRow {
	GameRow {
		id: game.id.clone(),
		name: game.name.clone(),
		host_id: game.host_id,
		max_players: game.max_players,
		status: game.status,
		seats: game.seats.clone(),
		closing: game.closing,
		park: game.park,
		rules: game.rules,
		pace_ms: game.pace_ms,
		undo_all: game.undo_all,
		ask_buy: game.ask_buy,
		practice: game.practice,
		paused: game.paused,
		may_undo: game.may_undo( user_id ),
		can_undo: game.undo.can_undo(),
		can_redo: game.undo.can_redo(),
		held: game.undo.held && game.bot_has_move(),
		requests: game.open_requests(),
		next_id: game.next_id.clone(),
		rev: game.rev,
		created_at: game.created_at,
		updated_at: game.updated_at,
	}
}

/// Somebody at a table that has not started.
#[schema( name = "GameSitting" )]
pub struct Sitting {
	pub user_id: u64,
	pub name: String,
	pub character: String,
	pub bot: bool,
}

/// A table after a change: game and view, or over MCP only id to happened. get_game has all of it.
#[schema]
pub struct GameOut {
	pub ok: bool,
	#[field( omit )]
	pub game: Option<GameRow>,
	/// The board as you see it. Not there in a lobby.
	#[field( omit )]
	pub view: Option<View>,
	/// The table's id.
	#[field( omit )]
	pub id: Option<String>,
	/// Goes up with every change to the table.
	#[field( omit )]
	pub rev: Option<u64>,
	/// The board's version, to send with a move.
	#[field( omit )]
	pub version: Option<u64>,
	#[field( omit )]
	pub status: Option<Status>,
	#[field( omit )]
	pub paused: Option<bool>,
	/// The options that were sent, as they are now.
	#[field( omit )]
	pub set: Option<Value>,
	/// Who sits at a table that has not started.
	#[field( omit )]
	pub seats: Option<Vec<Sitting>>,
	/// What a move did, in words.
	#[field( omit )]
	pub happened: Option<String>,
}

/// The whole table for a page or a script, and only what matters for a tool.
pub( super ) fn reply( c: &Ctx , game: &Game ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	let mut out = GameOut {
		ok: true,
		game: None,
		view: None,
		id: None,
		rev: None,
		version: None,
		status: None,
		paused: None,
		set: None,
		seats: None,
		happened: None,
	};
	if !c.is_tool.get() {
		out.view = game.state.as_ref().map( |state| view_for( state , state.seat_of( user_id ) ) );
		out.game = Some( row( game , user_id ) );
		return Ok( out );
	}
	out.id = Some( game.id.clone() );
	out.rev = Some( game.rev );
	out.version = game.state.as_ref().map( |state| state.version );
	out.status = Some( game.status );
	out.paused = Some( game.paused );
	if game.status == Status::Lobby {
		let sitting = |seat: &Seat| Sitting { user_id: seat.user_id , name: seat.name.clone() , character: seat.character.clone() , bot: seat.bot };
		out.seats = Some( game.seats.iter().map( sitting ).collect() );
	}
	Ok( out )
}

/// Runs a change, tells the pages, and wakes the computer players.
pub( super ) fn changed( c: &Ctx , work: impl FnOnce( &Tx ) -> Result<Game> ) -> Result<Game> {
	let scope = c.scope()?;
	let game = scope.store.write( work )?;
	c.app.changes.publish( &scope.id , tables::TOPIC );
	tables::kick( &c.app , &scope.id , &game );
	Ok( game )
}

/// The same, with the table as the answer.
pub( super ) fn change( c: &Ctx , work: impl FnOnce( &Tx ) -> Result<Game> ) -> Result<GameOut> {
	reply( c , &changed( c , work )? )
}

fn note( c: &Ctx , message: &str , id: &str , detail: Value ) {
	c.audit( Kind::Ui , message , json!( { "game_id": id , "detail": detail } ) );
}

#[schema]
pub struct GameIn {
	/// The table's id, from list_games.
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
}

#[schema]
pub struct ListGamesIn {
	#[field( flatten )]
	pub page: Page,
}

#[schema]
pub struct ListGamesOut {
	pub games: Vec<GameRow>,
	pub next: Option<u64>,
	pub total: u64,
}

/// Every table, newest first: open ones to join, and games to watch or look back at.
#[route( "GET /api/games" , summary = "List the tables" , tag = "Games" , mcp = "list_games" )]
fn list_games( c: &Ctx , input: ListGamesIn ) -> Result<ListGamesOut> {
	let user_id = c.user_id()?;
	let cut = input.page.cut( c.store()?.read( games::list )? );
	Ok( ListGamesOut {
		games: cut.rows.iter().map( |game| row( game , user_id ) ).collect(),
		next: cut.next,
		total: cut.total,
	} )
}

#[schema]
pub struct CreateGameIn {
	/// The table's name, 1 to 60 characters.
	#[field( max_length = 60 , error = "name must be 1 to 60 characters" )]
	pub name: String,
	/// Seats at the table, 2 to 4.
	#[field( minimum = 2 , maximum = 4 , default = 4 , error = "max_players must be 2, 3 or 4" )]
	pub max_players: usize,
	/// The park closes after this many rounds and the richest player wins: 25, 50, 100, or 0 for never.
	#[field( default = 100 )]
	pub closing: u32,
	/// The park to play in; list_boards has them.
	#[field( default = Park::standard() )]
	pub park: Park,
	/// The rules to play by. In classic (1990), shows and the puddle pay into the well, whoever lands there
	/// takes what is in it, and not being able to afford a stall ends the game. In standard (2006), that
	/// money goes to the bank, the well is a resting place, and a stall you cannot afford is left alone.
	#[field( default = Rules::Classic )]
	pub rules: Rules,
	/// How long each move stays up before a computer player's next: 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000 milliseconds. The last three show one thing at a time.
	#[field( default = 2500 )]
	pub pace_ms: u32,
	/// Ask people before a stall is bought. The printed rules buy it at once.
	#[field( default = false )]
	pub ask_buy: bool,
	/// For trying things out: yes or no answers at this table are not kept, in the day's summary or anywhere.
	#[field( default = false )]
	pub practice: bool,
	/// Who you play as: snail, toad, robin, beetle, hedgehog or newt. The first one when left out.
	#[field( omit )]
	pub character: Option<String>,
}

/// Open a table and take its first seat. You are its host.
#[route( "POST /api/games" , summary = "Open a table" , tag = "Games" , mcp = "create_game" )]
fn create_game( c: &Ctx , input: CreateGameIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	let game = changed( c , |tx| {
		games::create(
			tx,
			user_id,
			NewGame {
				name: &input.name,
				max_players: input.max_players,
				closing: input.closing,
				park: input.park,
				rules: input.rules,
				pace_ms: input.pace_ms,
				ask_buy: input.ask_buy,
				practice: input.practice,
				character: input.character.as_deref(),
			},
		)
	} )?;
	note( c , "opened a table" , &game.id , Value::Null );
	reply( c , &game )
}

#[schema]
pub struct GetGameIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The rev you have. When the table has not changed since, only changed (false) comes back.
	#[field( query )]
	pub rev: Option<u64>,
	/// The view.version you have. Only what is different since then comes back, in changes.
	#[field( query )]
	pub since: Option<u64>,
}

#[schema]
pub struct GetGameOut {
	/// Whether the table is newer than the rev you sent.
	pub changed: bool,
	pub game: Option<GameRow>,
	/// The board as you see it, or null in a lobby.
	pub view: Option<View>,
	/// With since, in place of game and view: the fields of view that are different now. players has only
	/// the players that changed, by seat, with their changed fields; stalls has the stalls that changed
	/// hands; log has the lines since then. Not there when since is no longer in the game's history.
	#[field( omit )]
	pub changes: Option<Value>,
}

/// Every stall with an owner, by name.
fn stalls( state: &State , view: &View ) -> Vec<StallView> {
	let named = |( space , owner ): ( usize , &Option<usize> )| {
		owner.map( |owner| StallView {
			space,
			name: state.park.spaces()[ space ].name.clone(),
			owner: Some( owner ),
			owner_name: view.players.get( owner ).map( |player| player.name.clone() ),
		} )
	};
	view.owners.iter().enumerate().filter_map( named ).collect()
}

/// The view with names and sentences in it, for an agent.
fn named( c: &Ctx , state: &State , you: Option<usize> , log_after: Option<u64> ) -> View {
	/// The newest lines of a whole view. get_game_history has them all.
	const LINES: usize = 20;
	let mut view = view_for( state , you );
	view.stalls = Some( stalls( state , &view ) );
	for player in &mut view.players {
		player.space = state.park.spaces().get( player.at ).map( |space| space.name.clone() );
	}
	let first = view.log.len().saturating_sub( LINES );
	view.log = match log_after {
		Some( version ) => view.log.into_iter().filter( |line| line.v > version ).collect(),
		None => view.log.split_off( first ),
	};
	for entry in &mut view.log {
		entry.text = Some( words::line( &c.app.language , entry , state ) );
	}
	view
}

/// What is different between two views, in the shape `changes` documents.
fn difference( old: &View , new: &View ) -> Result<Value> {
	let ( old , new ) = ( serde_json::to_value( old )? , serde_json::to_value( new )? );
	let unlike = |old: &Value , new: &Value| -> Map<String , Value> {
		let fields = new.as_object().into_iter().flatten();
		fields.filter( |( key , value )| old.get( key.as_str() ) != Some( value ) ).map( |( key , value )| ( key.clone() , value.clone() ) ).collect()
	};
	let mut out = unlike( &old , &new );
	// The stalls say the same with names.
	out.remove( "owners" );
	if let Some( players ) = out.get_mut( "players" ).and_then( Value::as_array_mut ) {
		let changed = players.iter().enumerate().filter_map( |( seat , player )| {
			let mut fields = unlike( &old[ "players" ][ seat ] , player );
			( !fields.is_empty() ).then( || {
				fields.insert( "seat".into() , seat.into() );
				Value::Object( fields )
			} )
		} );
		*players = changed.collect();
	}
	if out.contains_key( "stalls" ) {
		let list = |view: &Value| view[ "stalls" ].as_array().cloned().unwrap_or_default();
		let ( had , has ) = ( list( &old ) , list( &new ) );
		let mut changed: Vec<Value> = has.iter().filter( |stall| !had.contains( stall ) ).cloned().collect();
		for stall in had.iter().filter( |stall| has.iter().all( |now| now[ "space" ] != stall[ "space" ] ) ) {
			changed.push( json!( { "space": stall[ "space" ] , "name": stall[ "name" ] , "owner": null , "owner_name": null } ) );
		}
		out.insert( "stalls".into() , changed.into() );
	}
	out.insert( "version".into() , new[ "version" ].clone() );
	out.insert( "log".into() , new[ "log" ].clone() );
	Ok( Value::Object( out ) )
}

/// One table with its board. view.legal says what you may do now, and view.log what happened.
#[route(
	"GET /api/games/{id}",
	summary = "See a table",
	tag = "Games",
	errors = [ 404 ],
	mcp = "get_game",
	mcp_play,
	mcp_note = "Send since with the version you have, and only the changes come back. Spaces are numbered from 0 in walking order; 0 is the gate. view.stalls names the ones somebody has, and view.log has the newest 20 lines, in words. The player on turn rolls; buying and paying happen by themselves. With view.phase choose, place the free stall on one of view.choices. With view.phase buy, which only a table with ask_buy has, buy the stall you stand on or pass.",
)]
fn get_game( c: &Ctx , input: GetGameIn ) -> Result<GetGameOut> {
	let user_id = c.user_id()?;
	let scope = c.scope()?;
	let game = scope.store.read( |tx| games::get( tx , &input.id ) )?;
	// A look wakes a table the server was restarted under.
	tables::kick( &c.app , &scope.id , &game );
	if input.rev == Some( game.rev ) {
		return Ok( GetGameOut { changed: false , game: None , view: None , changes: None } );
	}
	let you = game.seat_of( user_id );
	if let ( Some( since ) , Some( state ) ) = ( input.since , &game.state )
		&& let Some( then ) = scope.store.read( |tx| Ok( games::state_at( tx , &game.id , since ).ok() ) )?
	{
		let mut changes = difference( &named( c , &then , you , None ) , &named( c , state , you , Some( since ) ) )?;
		changes[ "status" ] = json!( game.status );
		changes[ "paused" ] = game.paused.into();
		return Ok( GetGameOut { changed: since != state.version , game: None , view: None , changes: Some( changes ) } );
	}
	let view = game.state.as_ref().map( |state| if c.is_tool.get() { named( c , state , you , None ) } else { view_for( state , you ) } );
	Ok( GetGameOut { changed: true , game: Some( row( &game , user_id ) ) , view , changes: None } )
}

#[schema]
pub struct JoinGameIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// Who you play as: snail, toad, robin, beetle, hedgehog or newt. The first free one when left out.
	#[field( omit )]
	pub character: Option<String>,
}

/// Take a seat at a table that has not started.
#[route( "POST /api/games/{id}/join" , summary = "Join a table" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "join_game" )]
fn join_game( c: &Ctx , input: JoinGameIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	let out = change( c , |tx| games::join( tx , &input.id , user_id , input.character.as_deref() ) )?;
	note( c , "joined a table" , &input.id , Value::Null );
	Ok( out )
}

#[schema]
pub struct LeaveGameOut {
	pub ok: bool,
	/// Whether you were the last person there, so the table is gone.
	pub gone: bool,
}

/// Give up your seat at a table that has not started. The last person to leave closes it.
#[route( "POST /api/games/{id}/leave" , summary = "Leave a table" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "leave_game" )]
fn leave_game( c: &Ctx , input: GameIn ) -> Result<LeaveGameOut> {
	let user_id = c.user_id()?;
	let scope = c.scope()?;
	let left = scope.store.write( |tx| games::leave( tx , &input.id , user_id ) )?;
	c.app.changes.publish( &scope.id , tables::TOPIC );
	note( c , "left a table" , &input.id , Value::Null );
	Ok( LeaveGameOut { ok: true , gone: left.is_none() } )
}

#[schema]
pub struct SetCharacterIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// snail, toad, robin, beetle, hedgehog or newt.
	pub character: String,
}

/// Choose who you play as, before the game starts. No two players can be the same.
#[route( "POST /api/games/{id}/character" , summary = "Choose your character" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "set_character" )]
fn set_character( c: &Ctx , input: SetCharacterIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| games::set_character( tx , &input.id , user_id , &input.character ) )
}

/// Start the game with the players seated now. Only the host may.
#[route( "POST /api/games/{id}/start" , summary = "Start the game" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "start_game" )]
fn start_game( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let out = change( c , |tx| games::start( tx , &input.id , &by ) )?;
	note( c , "started a game" , &input.id , Value::Null );
	Ok( out )
}

#[schema]
pub struct MoveIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// roll the die, place a free stall, or buy the stall you stand on or pass.
	#[field( one_of = [ "roll" , "place" , "buy" , "pass" ] , error = "action must be roll, place, buy or pass" )]
	pub action: String,
	/// With place: the space the free stall goes on, one of view.legal.place.
	#[field( omit )]
	pub space: Option<usize>,
	/// view.version as you last saw it. A move made against an older version is refused.
	pub version: u64,
}

/// Make your move: roll the die, say where a free stall goes, or whether you buy a stall.
#[route( "POST /api/games/{id}/move" , summary = "Make a move" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "game_move" )]
fn game_move( c: &Ctx , input: MoveIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	let action = match ( input.action.as_str() , input.space ) {
		( "place" , Some( space ) ) => Action::Place( space ),
		( "place" , None ) => return Err( invalid_field( "space" , "space must say where the free stall goes" ).into() ),
		( "buy" , _ ) => Action::Buy( true ),
		( "pass" , _ ) => Action::Buy( false ),
		_ => Action::Roll,
	};
	let game = changed( c , |tx| games::play( tx , &input.id , user_id , input.version , action ) )?;
	let mut out = reply( c , &game )?;
	if let Some( state ) = game.state.as_ref().filter( |_| c.is_tool.get() ) {
		let lines = state.log.iter().filter( |line| line.v > input.version ).map( |line| words::line( &c.app.language , line , state ) );
		out.happened = Some( lines.collect::<Vec<_>>().join( " " ) );
	}
	Ok( out )
}

/// Start a game over at the same table: same players and settings, everyone's money and stalls back to
/// the start. A finished game can be restarted too. game_undo brings the old game back. Only the host or
/// an admin may.
#[route( "POST /api/games/{id}/restart" , summary = "Restart the game" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "restart_game" , destructive )]
fn restart_game( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let ( by , name ) = who( c )?;
	let out = change( c , |tx| games::restart( tx , &input.id , &by , &name ) )?;
	note( c , "restarted a game" , &input.id , Value::Null );
	Ok( out )
}

/// Stop a game with no winner. It stays, to be looked at. Only the host or an admin may.
#[route( "POST /api/games/{id}/end" , summary = "End the game" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "end_game" , destructive )]
fn end_game( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let out = change( c , |tx| games::end( tx , &input.id , &by ) )?;
	note( c , "ended a game" , &input.id , Value::Null );
	Ok( out )
}

#[schema]
pub struct RenameGameIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The new name, 1 to 60 characters.
	#[field( max_length = 60 , error = "name must be 1 to 60 characters" )]
	pub name: String,
}

/// Give a table a new name. Only the host or an admin may.
#[route( "POST /api/games/{id}/rename" , summary = "Rename a table" , tag = "Games" , errors = [ 403 , 404 ] , mcp = "rename_game" )]
fn rename_game( c: &Ctx , input: RenameGameIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let game = changed( c , |tx| games::rename( tx , &input.id , &by , &input.name ) )?;
	let mut out = reply( c , &game )?;
	out.set = c.is_tool.get().then( || json!( { "name": game.name } ) );
	Ok( out )
}

#[schema]
pub struct DeleteGameOut {
	pub ok: bool,
}

/// Delete a table with its history and chat. restore_game puts it back within ten minutes. Only the
/// host or an admin may.
#[route( "POST /api/games/{id}/delete" , summary = "Delete a table" , tag = "Games" , errors = [ 403 , 404 ] , mcp = "delete_game" , destructive )]
fn delete_game( c: &Ctx , input: GameIn ) -> Result<DeleteGameOut> {
	let by = c.actor()?.by();
	let scope = c.scope()?;
	scope.store.write( |tx| games::delete( tx , &input.id , &by ) )?;
	c.app.changes.publish( &scope.id , tables::TOPIC );
	note( c , "deleted a table" , &input.id , Value::Null );
	Ok( DeleteGameOut { ok: true } )
}

/// Put back a table deleted in the last ten minutes.
#[route( "POST /api/games/{id}/restore" , summary = "Restore a table" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "restore_game" )]
fn restore_game( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let out = change( c , |tx| games::restore( tx , &input.id , &by ) )?;
	note( c , "restored a table" , &input.id , Value::Null );
	Ok( out )
}

/// Open a new table like a finished one, with its computer players. Anyone from the old game who
/// asks after that joins the same new table.
#[route( "POST /api/games/{id}/again" , summary = "Play again" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "play_again" )]
fn play_again( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| games::play_again( tx , &input.id , user_id ) )
}

#[schema]
pub struct AddBotIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// How well it plays. The levels differ only in where a free stall goes, so the edge is small.
	#[field( one_of = [ "easy" , "normal" , "hard" ] , default = "normal" , error = "level must be easy, normal or hard" )]
	pub level: String,
}

/// Seat a computer player before the game starts. Only the host may.
#[route( "POST /api/games/{id}/bots/add" , summary = "Add a computer player" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "add_bot" )]
fn add_bot( c: &Ctx , input: AddBotIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	change( c , |tx| games::add_bot( tx , &input.id , &by , &input.level ) )
}

#[schema]
pub struct RemoveBotIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The computer player's user_id, from the table's seats.
	pub user_id: u64,
}

/// Take a computer player's seat away before the game starts. Only the host may.
#[route( "POST /api/games/{id}/bots/remove" , summary = "Remove a computer player" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "remove_bot" )]
fn remove_bot( c: &Ctx , input: RemoveBotIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	change( c , |tx| games::remove_bot( tx , &input.id , &by , input.user_id ) )
}

#[schema]
pub struct RemovePlayerIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The person's user_id, from the table's seats.
	pub user_id: u64,
}

/// Take a person's seat away before the game starts. They can join again. Only the host or an admin may.
#[route( "POST /api/games/{id}/players/remove" , summary = "Remove a player" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "remove_player" )]
fn remove_player( c: &Ctx , input: RemovePlayerIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let out = change( c , |tx| games::remove_player( tx , &input.id , &by , input.user_id ) )?;
	note( c , "removed a player" , &input.id , json!( { "user_id": input.user_id } ) );
	Ok( out )
}

#[schema]
pub struct AskSeatIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The computer player's seat, counted from 0.
	pub seat: usize,
}

/// Ask to play on for a computer player in a game that has started. It keeps playing until the host
/// answers; the host gets the seat at once.
#[route( "POST /api/games/{id}/seat-request" , summary = "Ask for a computer player's seat" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "request_seat" )]
fn request_seat( c: &Ctx , input: AskSeatIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| games::ask_seat( tx , &input.id , user_id , input.seat ) )
}

/// Take back your request for a computer player's seat.
#[route( "POST /api/games/{id}/seat-request/cancel" , summary = "Stop asking for a seat" , tag = "Games" , errors = [ 404 ] , mcp = "cancel_seat_request" )]
fn cancel_seat_request( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| games::cancel_ask( tx , &input.id , user_id ) )
}

#[schema]
pub struct AnswerSeatIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// Who asked, from the table's requests.
	pub user_id: u64,
	/// true gives them the seat, false turns them down.
	pub accept: bool,
}

/// Answer someone who asked for a computer player's seat. Only the host or an admin may.
#[route( "POST /api/games/{id}/seat-request/answer" , summary = "Answer a seat request" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "answer_seat_request" )]
fn answer_seat_request( c: &Ctx , input: AnswerSeatIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let out = change( c , |tx| games::answer_seat( tx , &input.id , &by , input.user_id , input.accept ) )?;
	note( c , "answered a seat request" , &input.id , json!( { "user_id": input.user_id , "accept": input.accept } ) );
	Ok( out )
}

#[schema]
pub struct SeatBotIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The seat, counted from 0.
	pub seat: usize,
	/// true hands the seat to a computer player, false gives it back to its person.
	pub bot: bool,
}

/// Hand the seat of someone who has gone away to a computer player, or give it back. Only the host or
/// an admin may.
#[route( "POST /api/games/{id}/seat-bot" , summary = "Hand a seat to the computer" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "set_seat_bot" )]
fn set_seat_bot( c: &Ctx , input: SeatBotIn ) -> Result<GameOut> {
	let ( by , name ) = who( c )?;
	let out = change( c , |tx| games::set_seat_bot( tx , &input.id , &by , input.seat , input.bot , &name ) )?;
	note( c , "changed who plays a seat" , &input.id , json!( { "seat": input.seat , "bot": input.bot } ) );
	Ok( out )
}

/// Who is asking, and the name the game's log gives them.
fn who( c: &Ctx ) -> Result<( crate::models::By , String )> {
	let actor = c.actor()?;
	Ok( ( actor.by() , actor.user.display_name.clone() ) )
}

#[schema]
pub struct AutoplayIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	pub on: bool,
}

/// Have the computer play your seat for you, or take it back.
#[route( "POST /api/games/{id}/autoplay" , summary = "Turn autoplay on or off" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "set_autoplay" )]
fn set_autoplay( c: &Ctx , input: AutoplayIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| games::set_auto( tx , &input.id , user_id , input.on ) )
}

#[schema]
pub struct GameOptionsIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000 milliseconds before each computer move. The last three show one thing at a time.
	#[field( omit )]
	pub pace_ms: Option<u32>,
	/// Rounds until the park closes: 25, 50, 100, or 0 for never.
	#[field( omit )]
	pub closing: Option<u32>,
	/// Whether everyone seated may undo, not only the host.
	#[field( omit )]
	pub undo_all: Option<bool>,
	/// Whether people are asked before a stall is bought.
	#[field( omit )]
	pub ask_buy: Option<bool>,
	/// Whether it is a practice table, whose yes or no answers are not kept.
	#[field( omit )]
	pub practice: Option<bool>,
}

/// Change a table's options at any time; what is left out stays. Only the host or an admin may.
#[route( "POST /api/games/{id}/options" , summary = "Change a table's options" , tag = "Games" , errors = [ 403 , 404 ] , mcp = "set_game_options" )]
fn set_game_options( c: &Ctx , input: GameOptionsIn ) -> Result<GameOut> {
	let by = c.actor()?.by();
	let options = Options { pace_ms: input.pace_ms , closing: input.closing , undo_all: input.undo_all , ask_buy: input.ask_buy , practice: input.practice };
	let game = changed( c , |tx| games::set_options( tx , &input.id , &by , options ) )?;
	let mut out = reply( c , &game )?;
	if c.is_tool.get() {
		let mut set = Map::new();
		let mut say = |key: &str , was_sent: bool , now: Value| if was_sent { set.insert( key.into() , now ); };
		say( "pace_ms" , input.pace_ms.is_some() , game.pace_ms.into() );
		say( "closing" , input.closing.is_some() , game.closing.into() );
		say( "undo_all" , input.undo_all.is_some() , game.undo_all.into() );
		say( "ask_buy" , input.ask_buy.is_some() , game.ask_buy.into() );
		say( "practice" , input.practice.is_some() , game.practice.into() );
		out.set = Some( set.into() );
	}
	Ok( out )
}

/// Take back the latest move, whoever made it. The computer players wait until someone moves or
/// resumes. The host may, and everyone seated when the host has allowed it.
#[route( "POST /api/games/{id}/undo" , summary = "Undo a move" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "game_undo" )]
fn undo_move( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let ( by , name ) = who( c )?;
	change( c , |tx| games::undo_move( tx , &input.id , &by , &name ) )
}

/// Make the move the latest undo took back again, with the same roll.
#[route( "POST /api/games/{id}/redo" , summary = "Redo a move" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "game_redo" )]
fn redo_move( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let ( by , name ) = who( c )?;
	change( c , |tx| games::redo_move( tx , &input.id , &by , &name ) )
}

#[schema]
pub struct GoBackIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// A version from the game's history.
	pub version: u64,
}

/// Put the board back as it stood after any move in the game's history, to play on from there. The
/// computer players wait until someone moves or resumes. Whoever may undo may.
#[route( "POST /api/games/{id}/back" , summary = "Go back to a move" , tag = "Games" , errors = [ 403 , 404 , 409 ] , mcp = "game_go_back" )]
fn go_back( c: &Ctx , input: GoBackIn ) -> Result<GameOut> {
	let ( by , name ) = who( c )?;
	change( c , |tx| games::go_back( tx , &input.id , &by , &name , input.version ) )
}

/// Let the game go on after an undo or a pause. Anyone seated may.
#[route( "POST /api/games/{id}/resume" , summary = "Resume the game" , tag = "Games" , errors = [ 404 , 409 ] , mcp = "resume_game" )]
fn resume_game( c: &Ctx , input: GameIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| games::resume( tx , &input.id , user_id ) )
}

#[schema]
pub struct HistoryOut {
	/// Every move, oldest first.
	pub steps: Vec<Step>,
}

/// Every move of a game, with what each one did.
#[route( "GET /api/games/{id}/history" , summary = "List a game's moves" , tag = "Games" , errors = [ 404 ] , mcp = "get_game_history" )]
fn get_history( c: &Ctx , input: GameIn ) -> Result<HistoryOut> {
	let steps = c.store()?.read( |tx| {
		games::get( tx , &input.id )?;
		games::steps( tx , &input.id )
	} )?;
	Ok( HistoryOut { steps } )
}

#[schema]
pub struct VersionIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// A version from the game's history.
	#[field( path )]
	pub version: u64,
}

#[schema]
pub struct VersionOut {
	pub view: View,
}

/// The board as it stood after one move.
#[route( "GET /api/games/{id}/history/{version}" , summary = "See an earlier board" , tag = "Games" , errors = [ 404 ] , mcp = "get_game_version" )]
fn get_version( c: &Ctx , input: VersionIn ) -> Result<VersionOut> {
	let view = c.store()?.read( |tx| {
		games::get( tx , &input.id )?;
		games::view_at( tx , &input.id , input.version )
	} )?;
	Ok( VersionOut { view } )
}

/// One space of the park.
#[schema( name = "GameSpace" )]
pub struct SpaceRow {
	/// Its place in walking order, from 0.
	pub at: usize,
	pub name: String,
	/// Its picture: art:<name> for one the page draws, else an address.
	pub image: String,
	/// gate, stall, tram, show, meadow, puddle, well or surprise.
	pub kind: String,
	/// The pair a stall belongs to, from 0; null for anything else.
	pub group: Option<usize>,
	/// What it costs to buy or visit: a stall, a show or the puddle. 0 for anything else.
	pub price: u32,
}

#[schema]
pub struct GetBoardIn {
	/// Which park, by its id. A table's own is in its park.
	#[field( query , default = Park::standard() )]
	pub park: Park,
}

#[schema]
pub struct BoardOut {
	pub name: String,
	/// How many spaces its long side has, both corners counted.
	pub columns: usize,
	/// The address of the picture in the middle, or null for the drawn scenery.
	pub center: Option<String>,
	/// The one for when the board stands on its short side, or null to use center.
	pub center_tall: Option<String>,
	pub scenery: Scenery,
	/// In walking order: clockwise from the gate in the bottom right corner.
	pub spaces: Vec<SpaceRow>,
	/// What passing the gate pays.
	pub pocket_money: u32,
	pub start_money: u32,
}

#[schema( name = "GameBoardName" )]
pub struct BoardName {
	pub id: Park,
	pub name: String,
}

#[schema]
pub struct BoardsOut {
	pub boards: Vec<BoardName>,
}

/// The parks a table can be opened in, the usual one first.
#[route( "GET /api/boards" , summary = "List the parks" , tag = "Games" , mcp = "list_boards" )]
fn list_boards( _c: &Ctx , _input: () ) -> Result<BoardsOut> {
	Ok( BoardsOut { boards: Park::all().map( |id| BoardName { id , name: id.layout().name.clone() } ).collect() } )
}

/// A park: every space in walking order, with what it costs.
#[route( "GET /api/board" , summary = "See a park's spaces" , tag = "Games" , mcp = "get_board" )]
fn get_board( _c: &Ctx , input: GetBoardIn ) -> Result<BoardOut> {
	let spaces = input.park.spaces().iter().enumerate().map( |( at , space )| {
		let ( kind , group , price ) = match space.kind {
			SpaceKind::Gate => ( "gate" , None , 0 ),
			SpaceKind::Stall { group , price } => ( "stall" , Some( usize::from( group ) ) , price ),
			SpaceKind::Tram => ( "tram" , None , 0 ),
			SpaceKind::Show => ( "show" , None , board::SHOW_PRICE ),
			SpaceKind::Meadow => ( "meadow" , None , 0 ),
			SpaceKind::Puddle => ( "puddle" , None , board::PUDDLE_PRICE ),
			SpaceKind::Well => ( "well" , None , 0 ),
			SpaceKind::Surprise => ( "surprise" , None , 0 ),
		};
		SpaceRow { at , name: space.name.clone() , image: space.image.clone() , kind: kind.to_string() , group , price }
	} );
	let layout = input.park.layout();
	Ok( BoardOut {
		name: layout.name.clone(),
		columns: layout.columns,
		center: layout.center.clone(),
		center_tall: layout.center_tall.clone(),
		scenery: layout.scenery,
		spaces: spaces.collect(),
		pocket_money: board::POCKET_MONEY,
		start_money: board::START_MONEY,
	} )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::engine::{ SeatInfo , SystemDice };

	#[test]
	fn the_changes_and_the_old_view_make_the_new_one() {
		let seat = |name: &str| SeatInfo { user_id: 0 , name: name.into() , character: "snail".into() , bot: false , level: String::new() };
		let old = State::new( &mut SystemDice , &[ seat( "Ann" ) , seat( "Bob" ) ] , 100 , Park::standard() , Rules::Classic );
		let stall = ( 0..old.owners.len() ).find( |at| old.park.price( *at ) > 0 ).unwrap();
		let mut new = old.clone();
		new.version += 1;
		new.players[ 1 ].cash -= 3;
		new.owners[ stall ] = Some( 1 );
		let see = |state: &State| {
			let mut view = view_for( state , Some( 0 ) );
			view.stalls = Some( stalls( state , &view ) );
			view
		};
		let there = difference( &see( &old ) , &see( &new ) ).unwrap();
		assert_eq!( there[ "players" ] , json!( [ { "seat": 1 , "cash": new.players[ 1 ].cash } ] ) );
		assert_eq!( ( &there[ "stalls" ][ 0 ][ "owner_name" ] , &there[ "version" ] ) , ( &json!( "Bob" ) , &json!( new.version ) ) );
		assert!( there.get( "owners" ).is_none() && there.get( "phase" ).is_none() && there.get( "park" ).is_none() );
		// Taken back, the stall is nobody's.
		let back = difference( &see( &new ) , &see( &old ) ).unwrap();
		assert_eq!( ( &back[ "stalls" ][ 0 ][ "space" ] , &back[ "stalls" ][ 0 ][ "owner" ] ) , ( &json!( stall ) , &Value::Null ) );
	}
}
