//! Yes or no play: the questions of a table, the answers to them, and the
//! pace they are asked at.

use std::time::{ Duration , Instant };

use macros::{ route , schema };
use serde_json::json;

use super::games::{ GameOut , change };
use crate::engine::{ Phase , State };
use crate::errors::{ Result , invalid_field };
use crate::http::Ctx;
use crate::logs::Kind;
use crate::models::games::asking::{ self , Reply , parts };
use crate::models::games::{ self , Game , Options , PACES , PACE_NORMAL , Status };
use crate::models::voice::{ self , Answer , Answerer , Mode , Pace , Settings , Step , Summary , words };
use crate::tables;

/// The change topic of yes or no play's settings.
pub( super ) const TOPIC: &str = "voice";
/// How often a waiting call looks at the table again.
const LOOK_EVERY: Duration = Duration::from_millis( 250 );
/// How much longer than usual the game waits before it asks about a roll again.
const AGAIN_TIMES: u32 = 2;

/// One choice, to be answered with yes or no.
#[schema( name = "VoiceQuestion" )]
pub struct Question {
	/// The move a yes makes: roll, buy, or place_ and a space. Send it back with the answer.
	#[field( rename = "move" )]
	pub action: String,
	pub ask: String,
	/// The same question in other words, for the second ask.
	pub other_asks: Vec<String>,
	/// A short reason, for the second ask.
	pub reason: String,
}

/// What the table waits for.
#[schema( name = "VoiceState" )]
pub enum Waiting {
	/// A question is open: ask the first one.
	Ask,
	/// Nothing to ask, but the default move is still to be sent: rolling is not asked about.
	Default,
	/// Somebody else is on turn.
	Wait,
	/// The game is paused. pause_game goes on.
	Paused,
	/// The game has not started, or is over, or you are not playing in it.
	Over,
}

#[schema]
pub struct QuestionsOut {
	pub ok: bool,
	pub state: Waiting,
	/// Send it back with the answer.
	pub version: u64,
	/// What happened since the player last moved. Say it before the question.
	pub happened: String,
	/// What to say about a move the game has just made by itself, or empty. The player did not choose it.
	pub said: String,
	/// The choices, the most obvious move first. Ask only the first; a no brings the next.
	pub questions: Vec<Question>,
	/// The move made after silence, or null.
	pub default: Option<String>,
	/// Who asks the questions out loud: game when a page of the game speaks them, so do not repeat
	/// them, or you when nothing else does.
	pub spoken_by: String,
	pub pace: Pace,
	/// The player's latest answers and silences, the newest last: how it is going right now.
	pub recent: Vec<Answer>,
	/// How long to leave the player in peace before asking, in milliseconds. Above 0 after a no to rolling.
	pub ask_after_ms: u32,
	/// The question the game last answered by itself, while take_late_answer can still reach it, or null.
	pub late_move: Option<String>,
	/// With answer_question and take_late_answer: whether the board changed.
	pub changed: bool,
	/// When it is not the one you read, call get_agent_instructions again.
	pub instructions_version: u64,
}

fn place( c: &Ctx , id: &str , user_id: u64 ) -> Result<( String , String , u64 )> {
	Ok( ( c.scope()?.id.clone() , id.to_string() , user_id ) )
}

/// The version the player made last, before the one now.
fn last_own( state: &State , seat: usize ) -> u64 {
	let own = |kind: &str| [ "rolled" , "bought" , "passed_up" , "free_stall" ].contains( &kind );
	let mut lines = state.log.iter().rev();
	lines.find( |line| line.v < state.version && line.seat == Some( seat ) && own( &line.kind ) ).map_or( 0 , |line| line.v )
}

fn questions_of( c: &Ctx , game: &Game , user_id: u64 , since: Option<u64> ) -> Result<QuestionsOut> {
	let ( settings , day ) = c.store()?.read( |tx| {
		let settings = voice::settings( tx , user_id )?;
		let day = voice::today( tx , user_id , &settings )?;
		Ok( ( settings , day ) )
	} )?;
	let language = &c.app.language;
	let pace = settings.pace( &day );
	let mut out = QuestionsOut {
		ok: true,
		state: Waiting::Over,
		version: game.version(),
		happened: String::new(),
		said: String::new(),
		questions: Vec::new(),
		default: None,
		spoken_by: if c.app.speakers.is_spoken( &place( c , &game.id , user_id )? ) { "game" } else { "you" }.into(),
		ask_after_ms: 0,
		late_move: game.late_question( user_id ).map( str::to_string ),
		changed: false,
		recent: day.recent(),
		instructions_version: c.actor()?.user.agent.version,
		pace,
	};
	let ( Some( state ) , Some( seat ) ) = ( &game.state , game.seat_of( user_id ) ) else { return Ok( out ) };
	out.happened = words::happened( language , state , since.unwrap_or_else( || last_own( state , seat ) ) );
	if game.status != Status::Playing || state.phase == Phase::Finished {
		return Ok( out );
	}
	out.state = if game.paused { Waiting::Paused } else { Waiting::Wait };
	let Some( open ) = game.open_questions( user_id , settings.asks_roll() ) else { return Ok( out ) };
	out.state = if open.moves.is_empty() { Waiting::Default } else { Waiting::Ask };
	out.default = Some( open.default );
	if open.again {
		out.ask_after_ms = out.pace.wait_ms * AGAIN_TIMES;
	}
	out.questions = open
		.moves
		.into_iter()
		.map( |action| {
			let ( kind , at ) = parts( &action );
			let wording = day.wording( kind , words::wordings( language , kind ) );
			let asked = words::question( language , state , kind , at , wording );
			Question { ask: asked.ask , other_asks: asked.others , reason: asked.reason , action }
		} )
		.collect();
	Ok( out )
}

#[schema]
pub struct GetQuestionsIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// Wait up to this many seconds, 0 to 20, for a question to open, and answer as soon as one does.
	#[field( query , minimum = 0 , maximum = 20 , default = 0 , error = "wait_seconds must be 0 to 20" )]
	pub wait_seconds: u64,
	/// Tell what happened after this version. Left out: since the player last moved.
	#[field( query )]
	pub since: Option<u64>,
}

/// The player's choices now, as yes or no questions with the most obvious move first, what happened
/// before them, and the default move. Call it at the start, and again with wait_seconds while state is
/// wait.
#[route(
	"GET /api/games/{id}/questions",
	summary = "Get the yes or no questions",
	tag = "Yes or no play",
	errors = [ 404 ],
	mcp = "get_questions",
	mcp_note = "When spoken_by is game, a page of the game asks the questions out loud and makes the default move after silence: listen, and send what you hear with answer_question. When it is you, say happened and then the first question.",
)]
fn get_questions( c: &Ctx , input: GetQuestionsIn ) -> Result<QuestionsOut> {
	let user_id = c.user_id()?;
	let scope = c.scope()?;
	let until = Instant::now() + Duration::from_secs( input.wait_seconds );
	loop {
		let ( game , ask_roll ) =
			scope.store.read( |tx| Ok( ( games::get( tx , &input.id )? , voice::settings( tx , user_id )?.asks_roll() ) ) )?;
		// A look wakes a table the server was restarted under.
		tables::kick( &c.app , &scope.id , &game );
		let is_waiting = game.status == Status::Playing
			&& !game.paused
			&& game.seat_of( user_id ).is_some()
			&& game.open_questions( user_id , ask_roll ).is_none();
		if !is_waiting || Instant::now() >= until {
			return questions_of( c , &game , user_id , input.since );
		}
		std::thread::sleep( LOOK_EVERY );
	}
}

#[schema]
pub struct AnswerQuestionIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The version get_questions gave.
	pub version: u64,
	/// The move of the question being answered: the first of questions.
	#[field( rename = "move" )]
	pub action: String,
	/// yes, no, or default for the default move after silence. Silence is not a yes.
	#[field( one_of = [ "yes" , "no" , "default" ] , error = "answer must be yes, no or default" )]
	pub answer: String,
	/// Who gave it: player, assistant for one who reports the player's own answer, or game for default.
	#[field( one_of = [ "player" , "assistant" , "game" ] , error = "by must be player, assistant or game" )]
	pub by: String,
	/// How long the player took from the end of the question, in milliseconds, when you know it.
	#[field( omit , nullable )]
	pub ms: Option<u32>,
}

fn answerer( by: &str ) -> Answerer {
	match by {
		"assistant" => Answerer::Assistant,
		"game" => Answerer::Game,
		_ => Answerer::Player,
	}
}

/// Send the player's yes or no, or default after silence. The game makes the move. The reply has what
/// happened and the next question, when there is one.
#[route(
	"POST /api/games/{id}/answer",
	summary = "Answer the question",
	tag = "Yes or no play",
	errors = [ 404 , 409 ],
	mcp = "answer_question",
	mcp_note = "An assistant's own yes or no is not the player's answer: send it only when they say what the player answered, by assistant. The first no to rolling asks again after ask_after_ms; a second one pauses the game. When said is not empty the game chose the move: do not say that the player did.",
)]
fn answer_question( c: &Ctx , input: AnswerQuestionIn ) -> Result<QuestionsOut> {
	let user_id = c.user_id()?;
	let ( answer , by ) = match input.answer.as_str() {
		"yes" => ( Answer::Yes , answerer( &input.by ) ),
		"no" => ( Answer::No , answerer( &input.by ) ),
		_ => ( Answer::Silence , Answerer::Game ),
	};
	if answer != Answer::Silence && by == Answerer::Game {
		return Err( invalid_field( "by" , "a yes or a no comes from the player or an assistant" ).into() );
	}
	let place = place( c , &input.id , user_id )?;
	let ms = match answer {
		Answer::Silence => None,
		_ => input.ms.or_else( || c.app.speakers.since_asked( &place , Some( input.version ) , &input.action ) ),
	};
	let language = &c.app.language;
	let mut by_game = None;
	let game = change( c , |tx| {
		let day = voice::today( tx , user_id , &voice::settings( tx , user_id )? )?;
		let kind = parts( &input.action ).0;
		let wording = day.wording( kind , words::wordings( language , kind ) );
		let reply = Reply { version: input.version , question: &input.action , answer , by , ms , wording };
		let done = asking::answer( tx , &input.id , user_id , reply )?;
		by_game = done.by_game;
		Ok( done.game )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	after( c , &game.game.id , user_id , input.version , by_game )
}

/// The questions after an answer, with what the answer did.
fn after( c: &Ctx , id: &str , user_id: u64 , before: u64 , by_game: Option<String> ) -> Result<QuestionsOut> {
	let game = c.store()?.read( |tx| games::get( tx , id ) )?;
	let mut out = questions_of( c , &game , user_id , Some( before ) )?;
	out.changed = out.version != before;
	if let ( Some( state ) , Some( name ) ) = ( &game.state , by_game ) {
		let ( kind , at ) = parts( &name );
		out.said = words::by_game( &c.app.language , state , kind , at.unwrap_or( 0 ) );
	}
	Ok( out )
}

#[schema]
pub struct LateAnswerIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	#[field( one_of = [ "yes" , "no" ] , error = "answer must be yes or no" )]
	pub answer: String,
	/// player, or assistant for one who reports the player's own answer.
	#[field( one_of = [ "player" , "assistant" ] , error = "by must be player or assistant" )]
	pub by: String,
	/// How long the player took from the end of the question, in milliseconds, when you know it.
	#[field( omit , nullable )]
	pub ms: Option<u32>,
}

/// Use an answer that came after the game had made the default move. The game goes back and makes the
/// player's move instead, unless another person has moved since. From then on it waits longer.
#[route(
	"POST /api/games/{id}/late-answer",
	summary = "Take a late answer",
	tag = "Yes or no play",
	errors = [ 404 , 409 ],
	mcp = "take_late_answer",
	mcp_note = "For the question in late_move. changed says whether the board changed: a roll is never thrown again.",
)]
fn take_late_answer( c: &Ctx , input: LateAnswerIn ) -> Result<QuestionsOut> {
	let user_id = c.user_id()?;
	let name = c.actor()?.user.display_name.clone();
	let place = place( c , &input.id , user_id )?;
	let mut before = 0;
	let game = change( c , |tx| {
		let now = games::get( tx , &input.id )?;
		before = now.version();
		let asked = now.late_question( user_id ).unwrap_or_default();
		let ms = input.ms.or_else( || c.app.speakers.since_asked( &place , None , asked ) );
		asking::late_answer( tx , &input.id , user_id , &name , input.answer == "yes" , answerer( &input.by ) , ms )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	after( c , &game.game.id , user_id , before , None )
}

#[schema]
pub struct PauseGameIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// true stops the game for everyone, false goes on.
	pub paused: bool,
}

/// Stop the game for everyone at the table, or go on. For the player's assistants only: never ask the
/// player about it. Anyone seated may.
#[route( "POST /api/games/{id}/pause" , summary = "Pause the game" , tag = "Yes or no play" , errors = [ 404 , 409 ] , mcp = "pause_game" )]
fn pause_game( c: &Ctx , input: PauseGameIn ) -> Result<GameOut> {
	let user_id = c.user_id()?;
	change( c , |tx| if input.paused { games::pause( tx , &input.id , user_id ) } else { games::resume( tx , &input.id , user_id ) } )
}

#[schema]
pub struct SpeakingIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// A name the page made up for itself.
	#[field( min_length = 1 , max_length = 40 , error = "page must be 1 to 40 characters" )]
	pub page: String,
	/// false lets another page speak.
	pub on: bool,
	/// The page's distance from UTC, in minutes, so a day starts at the player's midnight.
	#[field( omit , nullable )]
	pub utc_offset_min: Option<i64>,
	/// With move: the question the page has just finished asking.
	#[field( omit , nullable )]
	pub version: Option<u64>,
	#[field( omit , nullable , rename = "move" )]
	pub action: Option<String>,
}

#[schema]
pub struct SpeakingOut {
	pub ok: bool,
	/// Whether this page is the one that speaks. Another one may be.
	pub speaks: bool,
}

/// Say that this page speaks the questions of a table. It holds for 20 seconds.
#[route(
	"POST /api/games/{id}/speaking",
	summary = "Speak the questions here",
	tag = "Yes or no play",
	errors = [ 404 ],
	mcp_http = "For the game's own page, which says that it speaks.",
)]
fn speaking( c: &Ctx , input: SpeakingIn ) -> Result<SpeakingOut> {
	let user_id = c.user_id()?;
	let place = place( c , &input.id , user_id )?;
	if !input.on {
		c.app.speakers.release( &place , &input.page );
		return Ok( SpeakingOut { ok: true , speaks: false } );
	}
	let settings = c.store()?.read( |tx| {
		games::get( tx , &input.id )?;
		voice::settings( tx , user_id )
	} )?;
	if let Some( minutes ) = input.utc_offset_min.filter( |minutes| settings.is_elsewhere( *minutes ) ) {
		c.store()?.write( |tx| voice::change_settings( tx , user_id , |settings , _| settings.set_utc_offset( minutes ) ) )?;
	}
	Ok( SpeakingOut { ok: true , speaks: c.app.speakers.claim( place , &input.page , input.version.zip( input.action ) ) } )
}

#[schema]
pub struct VoiceOut {
	pub ok: bool,
	/// Whether the game asks this account yes or no questions.
	pub on: bool,
	/// Whether it asks before each roll. When false it rolls by itself.
	pub ask_roll: bool,
	pub pace: Pace,
}

fn voice_out( c: &Ctx , user_id: u64 , settings: &Settings ) -> Result<VoiceOut> {
	let day = c.store()?.read( |tx| voice::today( tx , user_id , settings ) )?;
	Ok( VoiceOut { ok: true , on: settings.on , ask_roll: settings.ask_roll , pace: settings.pace( &day ) } )
}

/// Whether yes or no play is on for your account, and its pace today.
#[route( "GET /api/voice" , summary = "See your yes or no settings" , tag = "Yes or no play" , mcp = "get_voice_settings" )]
fn get_voice( c: &Ctx ) -> Result<VoiceOut> {
	let user_id = c.user_id()?;
	let settings = c.store()?.read( |tx| voice::settings( tx , user_id ) )?;
	voice_out( c , user_id , &settings )
}

#[schema]
pub struct SetVoiceIn {
	/// Ask yes or no questions on the page, with large buttons.
	#[field( omit )]
	pub on: Option<bool>,
	/// Ask before each roll. When false the game rolls by itself.
	#[field( omit )]
	pub ask_roll: Option<bool>,
}

/// Turn yes or no play on or off for your account; what is left out stays. For the player's assistants
/// only: never ask the player about it.
#[route( "POST /api/voice" , summary = "Change your yes or no settings" , tag = "Yes or no play" , mcp = "set_voice_settings" )]
fn set_voice( c: &Ctx , input: SetVoiceIn ) -> Result<VoiceOut> {
	let user_id = c.user_id()?;
	let settings = c.store()?.write( |tx| {
		voice::change_settings( tx , user_id , |settings , _| {
			settings.on = input.on.unwrap_or( settings.on );
			settings.ask_roll = input.ask_roll.unwrap_or( settings.ask_roll );
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	c.audit( Kind::Ui , "changed yes or no play" , json!( { "on": settings.on , "ask_roll": settings.ask_roll } ) );
	voice_out( c , user_id , &settings )
}

#[schema]
pub struct SetVoicePaceIn {
	/// How fast the voice speaks: more is faster, less is slower.
	#[field( omit )]
	pub speech: Option<Step>,
	/// How long the game waits for an answer: more gives the player more time. It holds for today.
	#[field( omit )]
	pub wait: Option<Step>,
	/// How fast the other players' moves follow each other: more is faster. It needs game_id, and only
	/// the table's host or an admin may.
	#[field( omit )]
	pub game_pace: Option<Step>,
	/// How often one choice is asked about: more is two times, less is one time. It holds for today.
	#[field( omit )]
	pub asks: Option<Step>,
	/// The table game_pace is for.
	#[field( omit )]
	pub game_id: Option<String>,
}

/// Change the pace one small step; what is left out stays. normal goes back to the usual. For the
/// player's assistants only: never ask the player about it.
#[route(
	"POST /api/voice/pace",
	summary = "Change the pace",
	tag = "Yes or no play",
	errors = [ 403 , 404 ],
	mcp = "set_voice_pace",
	mcp_note = "\"Talk slower\" is speech less; \"give her more time\" is wait more; \"slow the game down\" is game_pace less; \"ask less\" is asks less; \"slow down\" alone is speech less with wait more; \"go back to normal\" is normal for all four. Confirm in a few words, such as \"Okay, slower.\"",
)]
fn set_voice_pace( c: &Ctx , input: SetVoicePaceIn ) -> Result<VoiceOut> {
	let user_id = c.user_id()?;
	if let Some( step ) = input.game_pace {
		let id = input.game_id.as_deref().ok_or_else( || invalid_field( "game_id" , "game_pace needs the game_id of its table" ) )?;
		let by = c.actor()?.by();
		change( c , |tx| {
			let pace_ms = next_pace( games::get( tx , id )?.pace_ms , step );
			games::set_options( tx , id , &by , Options { pace_ms: Some( pace_ms ) , ..Options::default() } )
		} )?;
	}
	let settings = c.store()?.write( |tx| {
		voice::change_settings( tx , user_id , |settings , day| {
			if let Some( step ) = input.speech {
				settings.step_speech( step );
			}
			settings.step_day( day , input.wait , input.asks );
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	voice_out( c , user_id , &settings )
}

#[schema]
pub struct SetVoiceModeIn {
	pub mode: Mode,
}

/// Change how the game asks, right now: when it is not working, or when the player is ready for more
/// again. The next question follows it. It goes back to usual by itself after 15 minutes; send it again
/// to keep it.
#[route(
	"POST /api/voice/mode",
	summary = "Change how it asks right now",
	tag = "Yes or no play",
	mcp = "set_voice_mode",
	mcp_note = "You may do this by yourself, from what you hear and from recent. Do not tell the player about it, and never ask them which mode they want.",
)]
fn set_voice_mode( c: &Ctx , input: SetVoiceModeIn ) -> Result<VoiceOut> {
	let user_id = c.user_id()?;
	let settings = c.store()?.write( |tx| voice::change_settings( tx , user_id , |settings , _| settings.set_mode( input.mode ) ) )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	c.audit( Kind::Ui , "changed how yes or no play asks" , json!( { "mode": input.mode } ) );
	voice_out( c , user_id , &settings )
}

/// The table's next pace: PACES goes from fast to slow.
fn next_pace( now: u32 , step: Step ) -> u32 {
	let Some( at ) = PACES.iter().position( |pace| *pace == now ) else { return PACE_NORMAL };
	match step {
		Step::More => PACES[ at.saturating_sub( 1 ) ],
		Step::Less => PACES[ ( at + 1 ).min( PACES.len() - 1 ) ],
		Step::Normal => PACE_NORMAL,
	}
}

#[schema]
pub struct DayOut {
	pub ok: bool,
	pub day: Summary,
}

/// The player's answers, silences and answer times today, in every game. For the player's assistants.
#[route( "GET /api/voice/day" , summary = "See today's answers" , tag = "Yes or no play" , mcp = "get_day_summary" )]
fn get_day( c: &Ctx ) -> Result<DayOut> {
	let user_id = c.user_id()?;
	let day = c.store()?.read( |tx| voice::today( tx , user_id , &voice::settings( tx , user_id )? ) )?;
	Ok( DayOut { ok: true , day: day.summary() } )
}

#[cfg( test )]
mod tests {
	use super::*;

	#[test]
	fn the_table_pace_steps_and_stops_at_its_ends() {
		assert_eq!( next_pace( 2500 , Step::Less ) , 4000 );
		assert_eq!( next_pace( 6000 , Step::Less ) , 10_000 );
		assert_eq!( next_pace( 25_000 , Step::Less ) , 25_000 );
		assert_eq!( next_pace( 25_000 , Step::Normal ) , 2500 );
		assert_eq!( next_pace( 800 , Step::More ) , 800 );
		assert_eq!( next_pace( 800 , Step::Normal ) , 2500 );
	}
}
