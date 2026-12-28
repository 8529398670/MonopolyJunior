//! Yes or no play: the questions of a table, the answers to them, and the
//! pace they are asked at.

use std::time::{ Duration , Instant };

use macros::{ route , schema };
use serde_json::json;

use super::agent::{ GUIDE , is_shared , only_for , own_of , starter_version , version_of };
use super::games::{ GameOut , change , changed };
use crate::db::Tx;
use crate::engine::{ Phase , State };
use crate::errors::{ Result , conflict , invalid_field };
use crate::http::Ctx;
use crate::language::fill;
use crate::logs::Kind;
use crate::models::agent::{ self , May , Notes , Own , OwnNotes };
use crate::models::games::asking::{ self , Reply , parts };
use crate::models::games::{ self , Game , Options , PACES , PACE_NORMAL , Status };
use crate::models::voice::silence::{ self , After , Due , Limit , Plan , Prompts };
use crate::models::voice::style::{ self , clean_names , Change , Encouragement , Energy , Manner , Narration , PlayerType , RollNo , Style };
use crate::models::voice::words::{ self , Ask };
use crate::models::voice::{ self , Answer , Answerer , Day , Heard , How , Mode , Pace , Quiet , QuietEvent , Settings , Step , Summary , Sync , Talker };
use crate::models::{ Role , users };
use crate::speakers::{ Place , Screen , Shows };
use crate::tables;
use crate::time::Time;

/// The change topic of yes or no play's settings.
pub( super ) const TOPIC: &str = "voice";
/// How often a waiting call looks at the table again.
const LOOK_EVERY: Duration = Duration::from_millis( 250 );
/// How much longer than usual the game waits before it asks about a roll again.
const AGAIN_TIMES: u32 = 2;
/// How long a tool waits for the player's turn when it does not say.
const TOOL_WAITS: u64 = 20;
/// How much longer than a move should take the screen is waited for.
const SCREEN_EXTRA: Duration = Duration::from_secs( 8 );
/// How long the longest wait of an agent is, in seconds.
const WAITS_MOST: u64 = 50;
/// How long one word takes to say at the normal speed, in milliseconds.
const WORD_MS: f64 = 400.0;
const NORMAL_RATE: f64 = 0.9;
/// An agent that has not come back this long after it should have is gone.
const AGENT_EXTRA: Duration = Duration::from_secs( 10 );
/// How much longer than the words take an agent may tell a move before the
/// next one is made.
const TELL_EXTRA: Duration = Duration::from_secs( 4 );
/// How many of today's silences the helpers see.
const QUIET_SHOWN: usize = 30;

/// One choice, to be answered with yes or no.
#[schema( name = "VoiceQuestion" )]
pub struct Question {
	/// The move a yes makes: roll, buy, or place_ and a space. Send it back with the answer.
	#[field( rename = "move" )]
	pub action: String,
	pub ask: String,
	/// How ask is put: ask, lead, remind or cheer.
	pub style: Manner,
	/// Whether ask has "say yes" in it. Send prompted with a yes that came after it.
	pub prompts_yes: bool,
	/// The same question in other words, for the later asks.
	pub other_asks: Vec<Ask>,
	/// A short reason, for a later ask, or empty.
	pub reason: String,
}

/// The player, for questions like "How much money do I have?".
#[schema( name = "VoiceYou" )]
pub struct You {
	/// The name to say this turn: the account's own and the nicknames take turns.
	pub name: String,
	pub cash: u32,
	/// The name of the space they stand on.
	pub space: String,
	/// The names of the stalls they own.
	pub stalls: Vec<String>,
}

/// The tone the player's helpers have chosen, for what you say yourself.
#[schema( name = "VoiceTone" )]
pub struct Tone {
	pub energy: Energy,
	pub encouragement: Encouragement,
	pub style: Manner,
	/// Very short sentences, one fact at a time.
	pub simple: bool,
	/// How much to tell of the game: lively, every step with your own small comments, or short.
	pub narration: Narration,
	pub player: PlayerType,
	pub roll_no: RollNo,
}

/// Something that has happened and is not on the player's screen yet.
#[schema( name = "VoiceShowing" )]
pub struct Showing {
	/// What to say about it.
	pub text: String,
	/// How long from now until the player can see it, in milliseconds. An estimate.
	pub in_ms: u64,
}

/// What to say about one step of a move, for a page that says it when it shows it.
#[schema( name = "VoiceLine" )]
pub struct Told {
	/// The number of the log's line.
	pub line: u64,
	/// The version of the move.
	pub version: u64,
	pub text: String,
}

/// What the table waits for.
#[schema( name = "VoiceState" )]
pub enum Waiting {
	/// A question is open: ask the first one.
	Ask,
	/// Nothing to ask, but the default move is still to be sent: rolling is not asked about.
	Default,
	/// Somebody else is on turn, or the screen is still showing the last move. Ask nothing, say what is
	/// in happened and showing, and call get_questions again.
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
	/// What to say to a yes or no just sent, or empty.
	pub praise: String,
	/// What is new since your last call and already on the player's screen. Say it before the question.
	pub happened: String,
	/// For the game's own page: what is in happened, step by step.
	#[field( omit )]
	pub lines: Option<Vec<Told>>,
	/// What is new and still on its way to the screen, the first to appear first. Say each one when its
	/// in_ms has passed, not before. It is told once.
	pub showing: Vec<Showing>,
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
	pub tone: Tone,
	/// For the game's own page: what to do while nobody answers.
	#[field( omit )]
	pub silence: Option<Prompts>,
	/// The player's money, space and stalls, or null when they are not in the game.
	pub you: Option<You>,
	/// What the player's own screen shows.
	pub screen: Screen,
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

/// How the voice and the table are for one player right now.
struct Now {
	settings: Settings,
	day: Day,
	style: Style,
	/// The board, with the names to say out loud in it.
	state: Option<State>,
}

/// Puts the name the game says this round in place of each person's account name.
fn say_names( tx: &Tx , game: &Game ) -> Result<Option<State>> {
	let mut state = game.state.clone();
	let round = state.as_ref().map_or( 0 , |state| state.round );
	for player in state.iter_mut().flat_map( |state| &mut state.players ).filter( |player| !player.bot ) {
		player.name = voice::settings( tx , player.user_id )?.style_at( &game.id ).name_in( &player.name , round );
	}
	Ok( state )
}

fn now_at( tx: &Tx , game: &Game , user_id: u64 , own: Option<&Own> ) -> Result<Now> {
	let settings = voice::settings( tx , user_id )?;
	let day = voice::today( tx , user_id , &settings )?;
	Ok( Now { style: settings.style_for( own , Some( &game.id ) ) , state: say_names( tx , game )? , day , settings } )
}

/// Which wordings the next question of a kind uses, the first ask first.
fn wordings( c: &Ctx , game: &Game , now: &Now , kind: &str ) -> Vec<usize> {
	words::order( &c.app.language , kind , &now.style , &now.day , game.practice.then( || game.version() ) )
}

fn screen_of( c: &Ctx , game: &Game , place: &Place ) -> Screen {
	c.app.screens.look( place , game.version() , tables::pause_before_next( game ) + SCREEN_EXTRA )
}

/// Everything about the questions now. `since` is the version after which news
/// is told; without one it is what this agent has not heard yet, or what came
/// after the player's last move.
fn questions_of( c: &Ctx , game: &Game , user_id: u64 , since: Option<u64> ) -> Result<QuestionsOut> {
	let own = own_of( c )?;
	let now = c.store()?.read( |tx| now_at( tx , game , user_id , own.as_ref() ) )?;
	let Now { settings , day , style , .. } = &now;
	let language = &c.app.language;
	let place = place( c , &game.id , user_id )?;
	let is_tool = c.is_tool.get();
	let agent = c.actor()?.key().map( |key| key.id.clone() ).filter( |_| is_tool );
	let screen = screen_of( c , game , &place );
	// The page itself asks once it has shown everything: only an agent waits.
	let is_moving = is_tool && screen.state == Shows::Moving;
	let mut out = QuestionsOut {
		ok: true,
		state: Waiting::Over,
		version: game.version(),
		praise: String::new(),
		happened: String::new(),
		lines: None,
		showing: Vec::new(),
		said: String::new(),
		questions: Vec::new(),
		default: None,
		spoken_by: if c.app.speakers.is_spoken( &place ) { "game" } else { "you" }.into(),
		ask_after_ms: 0,
		late_move: game.late_question( user_id ).map( str::to_string ),
		changed: false,
		recent: day.recent(),
		instructions_version: version_of( &c.actor()?.user.agent , own.as_ref() ),
		pace: settings.pace_in( day , style ),
		tone: Tone {
			energy: style.energy,
			encouragement: style.encouragement,
			style: style.style,
			simple: style.simple,
			narration: style.narration,
			player: style.player,
			roll_no: style.roll_no,
		},
		silence: None,
		you: None,
		screen,
	};
	let ( Some( state ) , Some( seat ) ) = ( &now.state , game.seat_of( user_id ) ) else { return Ok( out ) };
	let told = agent.as_ref().and_then( |key| c.app.told.last( &place , key ) ).filter( |told| *told <= state.version );
	let since = match ( since , told ) {
		( Some( since ) , _ ) => since,
		( None , Some( told ) ) => told,
		( None , None ) => last_own( state , seat ),
	};
	let shown = if is_moving { out.screen.version.unwrap_or( 0 ).min( state.version ) } else { state.version };
	let news = words::happened( language , state , seat , style , since , shown );
	out.happened = words::joined( &news );
	if !is_tool {
		out.lines = Some( news.into_iter().map( |said| Told { line: said.line , version: said.version , text: said.text } ).collect() );
	}
	if is_moving {
		let times = tables::appears( state , game.pace_ms , shown , c.app.screens.since_started( &place ) );
		let news = words::happened( language , state , seat , style , since.max( shown ) , state.version );
		out.showing = news.into_iter().map( |said| Showing { in_ms: times.get( &said.line ).copied().unwrap_or( 0 ) , text: said.text } ).collect();
		out.showing.sort_by_key( |showing| showing.in_ms );
	}
	if let Some( key ) = &agent {
		c.app.told.tell( &place , key , state.version );
	}
	out.you = Some( you_of( state , seat ) );
	if is_moving {
		out.state = Waiting::Wait;
		return Ok( out );
	}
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
	for action in open.moves {
		let ( kind , at ) = parts( &action );
		let asked = words::question( language , state , kind , at , style , &wordings( c , game , &now , kind ) );
		if out.questions.is_empty() {
			c.app.silences.open( &place , out.version , &action , Instant::now() );
			if !is_tool {
				out.silence = Some( words::prompts( language , state , kind , at , style , &asked , &settings.silence , out.pace.wait_ms ) );
			}
		}
		let mut asks = asked.asks.into_iter();
		let Some( first ) = asks.next() else { continue };
		out.questions.push( Question {
			ask: first.text,
			style: first.style,
			prompts_yes: first.prompts_yes,
			// Only the first question is asked now: the others come again after a no.
			other_asks: if out.questions.is_empty() || !is_tool { asks.collect() } else { Vec::new() },
			reason: asked.reason,
			action,
		} );
	}
	Ok( out )
}

/// The words of the question that is open, for one who heard something after
/// it, and whether the table is for practice.
pub( super ) fn open_question( c: &Ctx , id: &str , user_id: u64 , version: u64 , action: &str ) -> Result<( String , bool )> {
	let game = c.store()?.read( |tx| games::get( tx , id ) )?;
	let out = questions_of( c , &game , user_id , None )?;
	let question = out.questions.into_iter().next().filter( |question| version == out.version && question.action == action );
	let question = question.ok_or_else( || conflict( "that question is not open any more" ) )?;
	Ok( ( question.ask , game.practice ) )
}

fn you_of( state: &State , seat: usize ) -> You {
	let player = &state.players[ seat ];
	let spaces = state.park.spaces();
	let owned = state.owners.iter().enumerate().filter( |( _ , owner )| **owner == Some( seat ) );
	You {
		name: player.name.clone(),
		cash: player.cash,
		space: spaces.get( player.at ).map( |space| space.name.clone() ).unwrap_or_default(),
		stalls: owned.map( |( at , _ )| spaces[ at ].name.clone() ).collect(),
	}
}

/// How long it takes to say a text.
fn speech( text: &str , rate: f64 ) -> Duration {
	Duration::from_millis( ( text.split_whitespace().count() as f64 * WORD_MS * NORMAL_RATE / rate ) as u64 )
}

/// The agent is here. A page that asked in its place stops.
fn agent_is_back( c: &Ctx , place: &Place ) -> Result<()> {
	c.app.silences.expect_agent( place , None , None );
	if c.app.speakers.end_backup( place ) {
		c.app.changes.publish( &c.scope()?.id , TOPIC );
	}
	Ok( () )
}

/// Notes by when the agent should be back after this reply: once it has said
/// what is in it and has given the player time to answer.
fn expect_agent( c: &Ctx , place: &Place , out: &QuestionsOut ) {
	let now = Instant::now();
	let rate = out.pace.speech_rate;
	// One after the other, and none before its time.
	let mut takes = speech( &format!( "{} {} {}" , out.praise , out.said , out.happened ) , rate );
	for showing in &out.showing {
		takes = takes.max( Duration::from_millis( showing.in_ms ) ) + speech( &showing.text , rate );
	}
	let said = now + takes;
	let due = match out.state {
		Waiting::Over | Waiting::Paused => None,
		Waiting::Wait | Waiting::Default => Some( said ),
		Waiting::Ask => {
			let ask = out.questions.first().map( |question| speech( &question.ask , rate ) ).unwrap_or_default();
			let asked = said + ask + Duration::from_millis( out.ask_after_ms.into() );
			c.app.silences.change( place , |open| open.latest = asked );
			Some( asked + Duration::from_millis( out.pace.wait_ms.into() ) )
		}
	};
	// While a page asks, the agent only listens.
	let is_mine = out.spoken_by == "you";
	let has_news = !( out.happened.is_empty() && out.showing.is_empty() );
	c.app.silences.expect_agent( place , due.filter( |_| is_mine ).map( |due| due + AGENT_EXTRA ) , ( is_mine && has_news ).then( || said + TELL_EXTRA ) );
}

/// Waits as `look_on` does. While an agent is in here it is not missed.
fn watch( c: &Ctx , id: &str , user_id: u64 , seconds: u64 , since: Option<u64> ) -> Result<QuestionsOut> {
	if !c.is_tool.get() {
		return look_on( c , id , user_id , seconds , since );
	}
	let place = place( c , id , user_id )?;
	agent_is_back( c , &place )?;
	let out = look_on( c , id , user_id , seconds , since )?;
	expect_agent( c , &place , &out );
	Ok( out )
}

/// Waits up to `seconds` for something to ask, and for the screen to have
/// shown what came before it. An agent hears of a move as soon as it is made,
/// with the time until the screen shows it, so that it is not left silent.
fn look_on( c: &Ctx , id: &str , user_id: u64 , seconds: u64 , since: Option<u64> ) -> Result<QuestionsOut> {
	let scope = c.scope()?;
	let place = place( c , id , user_id )?;
	let until = Instant::now() + Duration::from_secs( seconds );
	// Without a key nothing says what an agent has heard, and the same news would come for ever.
	let is_told = c.is_tool.get() && c.actor()?.key().is_some();
	let mut looked = None;
	loop {
		let ( game , ask_roll ) = scope.store.read( |tx| Ok( ( games::get( tx , id )? , voice::settings( tx , user_id )?.asks_roll() ) ) )?;
		// A look wakes a table the server was restarted under.
		tables::kick( &c.app , &scope.id , &game );
		let is_playing = game.status == Status::Playing && !game.paused && game.seat_of( user_id ).is_some();
		let is_waiting = is_playing && game.open_questions( user_id , ask_roll ).is_none();
		let is_moving = c.is_tool.get() && screen_of( c , &game , &place ).state == Shows::Moving;
		if !( is_waiting || is_moving ) || Instant::now() >= until {
			return questions_of( c , &game , user_id , since );
		}
		if is_told && looked != Some( game.version() ) {
			looked = Some( game.version() );
			let out = questions_of( c , &game , user_id , since )?;
			if !out.happened.is_empty() || !out.showing.is_empty() {
				return Ok( out );
			}
		}
		std::thread::sleep( LOOK_EVERY );
	}
}

#[schema]
pub struct GetQuestionsIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// Wait up to this many seconds, 0 to 50, for a question to open, and answer as soon as one does. Left
	/// out, an MCP tool waits 20 and anything else 0.
	#[field( query , minimum = 0 , maximum = 50 , error = "wait_seconds must be 0 to 50" )]
	pub wait_seconds: Option<u64>,
	/// Tell what happened after this version. Left out, an MCP tool gets only what it has not been told
	/// yet, and anything else what happened since the player last moved.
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
	mcp_play,
	mcp_note = "When spoken_by is game, a page of the game asks the questions out loud and makes the default move after silence: listen, and send what you hear with answer_question. When it is you, say happened and then ask the first question, in your own words if your instructions say so. A move is told as soon as it is made: say each part of showing when its in_ms has passed. The question comes once the screen has shown the moves.",
)]
fn get_questions( c: &Ctx , input: GetQuestionsIn ) -> Result<QuestionsOut> {
	watch( c , &input.id , c.user_id()? , waits( c , input.wait_seconds ) , input.since )
}

fn waits( c: &Ctx , asked: Option<u64> ) -> u64 {
	asked.unwrap_or( if c.is_tool.get() { TOOL_WAITS } else { 0 } )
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
	/// The words you heard, as you heard them, for the player's helpers. Up to 300 characters.
	#[field( default = "" , max_length = 300 , error = "heard must be at most 300 characters" )]
	pub heard: String,
	/// Whether the question before the answer had "say yes" in it.
	#[field( default = false )]
	pub prompted: bool,
	/// For the game's own page: how the answer came.
	#[field( omit , nullable )]
	pub how: Option<How>,
	/// Wait up to this many seconds, 0 to 50, for the next question to open, and answer as soon as one
	/// does. Left out, an MCP tool waits 20 and anything else 0.
	#[field( omit , nullable , minimum = 0 , maximum = 50 , error = "wait_seconds must be 0 to 50" )]
	pub wait_seconds: Option<u64>,
}

fn answerer( by: &str ) -> Answerer {
	match by {
		"assistant" => Answerer::Assistant,
		"game" => Answerer::Game,
		_ => Answerer::Player,
	}
}

/// Send the player's yes or no, or default after silence. The game makes the move. The reply has what
/// the move did, and the next question when one is open already.
#[route(
	"POST /api/games/{id}/answer",
	summary = "Answer the question",
	tag = "Yes or no play",
	errors = [ 404 , 409 ],
	mcp = "answer_question",
	mcp_play,
	mcp_note = "The reply comes at once: showing has what the move did, with the time until the player sees each part. Tell it in that order, then call get_questions for the next question. An assistant's own yes or no is not the player's answer: send it only when they say what the player answered, by assistant. With tone.roll_no ask_again, a no to rolling changes nothing and the game asks again; with pause, the first asks again after ask_after_ms and the second pauses the game. In mode no_limit default is refused while a question is open. When said is not empty the game chose the move: do not say that the player did.",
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
	let open_for = c.app.silences.since_first( &place , input.version , &input.action ).unwrap_or_default();
	let mut by_game = None;
	let mut praise = String::new();
	let own = own_of( c )?;
	let game = changed( c , |tx| {
		let game = games::get( tx , &input.id )?;
		let now = now_at( tx , &game , user_id , own.as_ref() )?;
		let kind = parts( &input.action ).0;
		let wording = wordings( c , &game , &now , kind ).first().copied().unwrap_or( 1 );
		let reply = Reply {
			version: input.version,
			question: &input.action,
			answer,
			by,
			ms,
			wording,
			heard: input.heard.trim(),
			prompted: input.prompted && answer == Answer::Yes,
			how: input.how.filter( |_| answer != Answer::Silence ),
			may_default: now.settings.silence.long_does == After::PlayOn && open_for >= long_of( &now.settings.silence ),
		};
		let done = asking::answer( tx , &input.id , user_id , reply )?;
		by_game = done.by_game;
		// A no that is no answer is not one to be happy about.
		let is_nothing = kind == "roll" && answer == Answer::No && now.style.roll_no == RollNo::AskAgain;
		if let ( Some( state ) , Some( seat ) ) = ( &now.state , game.seat_of( user_id ) )
			&& answer != Answer::Silence
			&& !is_nothing
		{
			let yes = ( answer == Answer::Yes ).then_some( ( kind , input.version ) );
			praise = words::praise( &c.app.language , &now.style , &state.players[ seat ].name , yes );
		}
		Ok( done.game )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	let mut out = after( c , &game , user_id , input.version , by_game , waits( c , input.wait_seconds ) )?;
	out.praise = praise;
	Ok( out )
}

/// The questions after an answer, with what the answer did. `game` is the
/// table as the answer left it.
fn after( c: &Ctx , game: &Game , user_id: u64 , before: u64 , by_game: Option<String> , seconds: u64 ) -> Result<QuestionsOut> {
	// An agent also hears what it had not been told before the answer.
	let since = ( !c.is_tool.get() ).then_some( before );
	let mut out = watch( c , &game.id , user_id , seconds , since )?;
	out.changed = game.version() != before;
	if let ( Some( state ) , Some( name ) ) = ( &game.state , by_game ) {
		let ( kind , at ) = parts( &name );
		out.said = words::by_game( &c.app.language , state , kind , at.unwrap_or( 0 ) );
	}
	Ok( out )
}

fn long_of( plan: &Plan ) -> Duration {
	Duration::from_secs( u64::from( plan.long_minutes ) * 60 )
}

/// Keeps what was done in a silence, for the helpers.
fn note_quiet( c: &Ctx , user_id: u64 , id: &str , action: &str , event: QuietEvent , does: Option<silence::Does> , seconds: u32 ) -> Result<()> {
	let quiet = Quiet { at: Time::now() , game: id.to_string() , kind: parts( action ).0.to_string() , event , does , seconds };
	c.store()?.write( |tx| voice::record_quiet( tx , user_id , quiet ) )
}

#[schema]
pub struct WaitIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The version of the question you have just asked.
	pub version: u64,
	/// The move of that question.
	#[field( rename = "move" )]
	pub action: String,
	/// Wait up to this many seconds, 0 to 50, and answer as soon as there is something to do. Left out
	/// it is 50.
	#[field( omit , nullable , minimum = 0 , maximum = 50 , error = "wait_seconds must be 0 to 50" )]
	pub wait_seconds: Option<u64>,
}

/// What to do now, while the player has not answered you.
#[schema( name = "SilenceState" )]
pub enum Doing {
	/// Say what is in say, then call wait_for_answer again.
	Say,
	/// Say nothing to the player. Tell the helper what is in tell_helper, then call wait_for_answer
	/// again.
	Tell,
	/// Say nothing, and call wait_for_answer again.
	Wait,
	/// Somebody has answered or tapped, or the game played on by itself: go on with next.
	Moved,
	/// The game is paused. Wait for the helper.
	Paused,
}

#[schema]
pub struct WaitOut {
	pub ok: bool,
	pub state: Doing,
	/// What to say to the player, or empty. It ends with the question that is open.
	pub say: String,
	/// Whether say has "say yes" in it. Send prompted with a yes that comes after it.
	pub prompts_yes: bool,
	/// What to tell the helper, quietly, or empty.
	pub tell_helper: String,
	/// How long the question has been open, in seconds.
	pub open_seconds: u64,
	/// With moved: what get_questions says now.
	pub next: Option<QuestionsOut>,
}

/// Wait for the player's answer after you have asked. It comes back when somebody has answered or
/// tapped, or when it is time to say something again, with the words. Call it after every question and
/// after everything it has you say, until its state is moved or paused.
#[route(
	"POST /api/games/{id}/wait",
	summary = "Wait for an answer",
	tag = "Yes or no play",
	errors = [ 404 , 409 ],
	mcp = "wait_for_answer",
	mcp_play,
	mcp_note = "This is what keeps a silence from ending the game. As soon as you hear an answer, send it with answer_question and leave this. The times and the words come from the helpers' plan (set_silence_plan). Say the words in your own way, and keep the question at the end. If you do not come back, the game's page asks by itself.",
)]
fn wait_for_answer( c: &Ctx , input: WaitIn ) -> Result<WaitOut> {
	let user_id = c.user_id()?;
	let scope = c.scope()?;
	let place = place( c , &input.id , user_id )?;
	let own = own_of( c )?;
	let until = Instant::now() + Duration::from_secs( input.wait_seconds.unwrap_or( WAITS_MOST ) );
	let mut out = WaitOut { ok: true , state: Doing::Wait , say: String::new() , prompts_yes: false , tell_helper: String::new() , open_seconds: 0 , next: None };
	agent_is_back( c , &place )?;
	loop {
		let ( game , now ) = scope.store.read( |tx| {
			let game = games::get( tx , &input.id )?;
			let now = now_at( tx , &game , user_id , own.as_ref() )?;
			Ok( ( game , now ) )
		} )?;
		tables::kick( &c.app , &scope.id , &game );
		if game.paused {
			out.state = Doing::Paused;
			return Ok( out );
		}
		let open = game.open_questions( user_id , now.settings.asks_roll() ).filter( |open| game.version() == input.version && open.moves.first() == Some( &input.action ) );
		let ( Some( _ ) , Some( state ) ) = ( open , &now.state ) else {
			out.state = Doing::Moved;
			out.next = Some( watch( c , &input.id , user_id , 0 , None )? );
			return Ok( out );
		};
		let at = Instant::now();
		let open = c.app.silences.open( &place , input.version , &input.action , at );
		out.open_seconds = open.first.elapsed().as_secs();
		// A page that asks out loud keeps the time as well.
		let is_mine = !c.app.speakers.is_spoken( &place );
		let pace = now.settings.pace_in( &now.day , &now.style );
		let ( kind , space ) = parts( &input.action );
		let asked = words::question( &c.app.language , state , kind , space , &now.style , &wordings( c , &game , &now , kind ) );
		let prompts = words::prompts( &c.app.language , state , kind , space , &now.style , &asked , &now.settings.silence , pace.wait_ms );
		let limit = ( pace.mode != Mode::NoLimit ).then_some( Limit { asks: pace.asks , wait_ms: pace.wait_ms } );
		let ( due_at , due ) = prompts.due( &open , limit.as_ref() );
		if is_mine && at >= due_at {
			let quiet = u32::try_from( at.saturating_duration_since( open.latest ).as_secs() ).unwrap_or( u32::MAX );
			let note = |event: QuietEvent , does: Option<silence::Does>| note_quiet( c , user_id , &input.id , &input.action , event , does , quiet );
			let minutes = now.settings.silence.long_minutes.to_string();
			let long = fill( c.app.language.get( "voice.silence.long" ) , &[ ( "minutes" , &minutes ) ] );
			match due {
				Due::Say( prompt ) => {
					let said = at + speech( &prompt.text , pace.speech_rate );
					c.app.silences.change( &place , |open| {
						open.done += 1;
						open.latest = said;
					} );
					let next = prompts.next( open.done + 1 , open.is_long ).map_or( pace.wait_ms , |( _ , ms )| ms );
					let next = if limit.is_some() { pace.wait_ms } else { next };
					c.app.silences.expect_agent( &place , Some( said + Duration::from_millis( next.into() ) + AGENT_EXTRA ) , None );
					note( QuietEvent::Asked , Some( prompt.does ) )?;
					if prompt.does.asks() {
						( out.state , out.say , out.prompts_yes ) = ( Doing::Say , prompt.text.clone() , prompt.prompts_yes );
					} else {
						( out.state , out.tell_helper ) = ( Doing::Tell , c.app.language.get( "voice.silence.note" ).to_string() );
					}
					return Ok( out );
				}
				Due::Long => {
					c.app.silences.change( &place , |open| open.is_long = true );
					note( QuietEvent::Long , None )?;
					if now.settings.silence.long_does == After::KeepAsking {
						c.app.silences.expect_agent( &place , Some( at + AGENT_EXTRA ) , None );
						( out.state , out.tell_helper ) = ( Doing::Tell , long );
						return Ok( out );
					}
				}
				Due::Pause => {
					note( QuietEvent::Paused , None )?;
					changed( c , |tx| games::pause( tx , &input.id , user_id ) )?;
					( out.state , out.tell_helper ) = ( Doing::Paused , long );
					return Ok( out );
				}
				Due::PlayOn => {
					if limit.is_none() {
						note( QuietEvent::PlayedOn , None )?;
						out.tell_helper = long;
					}
					let silent = AnswerQuestionIn {
						id: input.id,
						version: input.version,
						action: input.action,
						answer: "default".into(),
						by: "game".into(),
						ms: None,
						heard: String::new(),
						prompted: false,
						how: None,
						wait_seconds: Some( 0 ),
					};
					( out.state , out.next ) = ( Doing::Moved , Some( answer_question( c , silent )? ) );
					return Ok( out );
				}
			}
			continue;
		}
		if at >= until {
			let due = is_mine.then( || due_at.max( at ) + AGENT_EXTRA );
			c.app.silences.expect_agent( &place , due , None );
			return Ok( out );
		}
		std::thread::sleep( LOOK_EVERY.min( until - at ) );
	}
}

#[schema]
pub struct QuietIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// The move of the question that is open.
	#[field( rename = "move" )]
	pub action: String,
	pub event: QuietEvent,
	#[field( omit , nullable )]
	pub does: Option<silence::Does>,
	/// How long the silence before it was, or how long a sound held, in seconds.
	#[field( maximum = 86400 , error = "seconds must be at most 86400" )]
	pub seconds: u32,
}

#[schema]
pub struct QuietOut {
	pub ok: bool,
}

/// Keep what the page did while nobody answered, for the player's helpers.
#[route(
	"POST /api/games/{id}/quiet",
	summary = "Say what was done in a silence",
	tag = "Yes or no play",
	errors = [ 404 , 409 ],
	mcp_http = "For the game's own page, which says what it did in a silence.",
)]
fn quiet( c: &Ctx , input: QuietIn ) -> Result<QuietOut> {
	let user_id = c.user_id()?;
	let game = c.store()?.read( |tx| games::get( tx , &input.id ) )?;
	if game.seat_of( user_id ).is_none() || ![ "roll" , "buy" , "place" ].contains( &parts( &input.action ).0 ) {
		return Err( conflict( "there is no such question for you" ).into() );
	}
	note_quiet( c , user_id , &input.id , &input.action , input.event , input.does , input.seconds )?;
	Ok( QuietOut { ok: true } )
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
	mcp_play,
	mcp_note = "For the question in late_move. changed says whether the board changed: a roll is never thrown again.",
)]
fn take_late_answer( c: &Ctx , input: LateAnswerIn ) -> Result<QuestionsOut> {
	let user_id = c.user_id()?;
	let name = c.actor()?.user.display_name.clone();
	let place = place( c , &input.id , user_id )?;
	let mut before = 0;
	let game = changed( c , |tx| {
		let now = games::get( tx , &input.id )?;
		before = now.version();
		let asked = now.late_question( user_id ).unwrap_or_default();
		let ms = input.ms.or_else( || c.app.speakers.since_asked( &place , None , asked ) );
		asking::late_answer( tx , &input.id , user_id , &name , input.answer == "yes" , answerer( &input.by ) , ms )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	after( c , &game , user_id , before , None , waits( c , None ) )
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
#[route( "POST /api/games/{id}/pause" , summary = "Pause the game" , tag = "Yes or no play" , errors = [ 404 , 409 ] , mcp = "pause_game" , mcp_play )]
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
	/// true asks to stand in for an agent that has gone quiet. It is refused while there is none, or
	/// while the agent is still in time.
	#[field( default = false )]
	pub backup: bool,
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
	/// Whether an agent has been heard from at this table in the last minute and a half.
	pub agent_here: bool,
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
	let agent_here = c.app.silences.has_agent( &place , Instant::now() );
	if !input.on {
		c.app.speakers.release( &place , &input.page );
		return Ok( SpeakingOut { ok: true , speaks: false , agent_here } );
	}
	let settings = c.store()?.read( |tx| {
		games::get( tx , &input.id )?;
		voice::settings( tx , user_id )
	} )?;
	if let Some( minutes ) = input.utc_offset_min.filter( |minutes| settings.is_elsewhere( *minutes ) ) {
		c.store()?.write( |tx| voice::change_settings( tx , user_id , |settings , _| settings.set_utc_offset( minutes ) ) )?;
	}
	let is_new = input.backup && !c.app.speakers.is_backup( &place , &input.page );
	let overdue = c.app.silences.overdue( &place , Instant::now() ).filter( |_| settings.on && settings.silence.backup && settings.talker == Talker::Agent );
	if is_new && overdue.is_none() {
		c.app.speakers.release( &place , &input.page );
		return Ok( SpeakingOut { ok: true , speaks: false , agent_here } );
	}
	let speaks = c.app.speakers.claim( place , &input.page , input.version.zip( input.action.clone() ) , input.backup );
	if let Some( late ) = overdue.filter( |_| is_new && speaks ) {
		note_quiet( c , user_id , &input.id , input.action.as_deref().unwrap_or( "roll" ) , QuietEvent::AgentGone , None , ( late + AGENT_EXTRA ).as_secs() as u32 )?;
	}
	Ok( SpeakingOut { ok: true , speaks , agent_here } )
}

#[schema]
pub struct ShownIn {
	#[field( path , min_length = 1 , error = "invalid game id" )]
	pub id: String,
	/// A name the page made up for itself.
	#[field( min_length = 1 , max_length = 40 , error = "page must be 1 to 40 characters" )]
	pub page: String,
	/// The last version whose moves the page has shown.
	pub version: u64,
	/// Whether something is still moving.
	pub moving: bool,
	/// false when the page is hidden or shows something else now.
	pub on: bool,
}

#[schema]
pub struct ShownOut {
	pub ok: bool,
}

/// Say what this page shows of a table, so that an agent does not talk about a move before the player
/// can see it. It holds for 20 seconds.
#[route(
	"POST /api/games/{id}/shown",
	summary = "Say what the screen shows",
	tag = "Yes or no play",
	mcp_http = "For the game's own page, which says what it shows.",
)]
fn shown( c: &Ctx , input: ShownIn ) -> Result<ShownOut> {
	let place = place( c , &input.id , c.user_id()? )?;
	c.app.screens.report( place , &input.page , input.on.then_some( ( input.version , input.moving ) ) );
	Ok( ShownOut { ok: true } )
}

/// A change to how the game speaks that holds at one table only.
#[schema( name = "VoiceGameChange" )]
pub struct GameChange {
	pub game_id: String,
	/// What is different there. The rest is as in style.
	pub change: Change,
}

#[schema]
pub struct VoiceOut {
	pub ok: bool,
	/// Whether the game asks this account yes or no questions.
	pub on: bool,
	/// Whether it asks before each roll. When false it rolls by itself.
	pub ask_roll: bool,
	/// Who talks with the player.
	pub talker: Talker,
	/// Whether the board waits for the voice.
	pub sync: Sync,
	pub pace: Pace,
	/// How the game speaks, from now on. An agent gets its own tone here.
	#[field( omit )]
	pub style: Option<Style>,
	/// What holds at one table only, until it is kept or dropped with set_voice_style.
	#[field( omit )]
	pub game_change: Option<GameChange>,
	/// What the player's helpers wrote about them, for every agent.
	#[field( omit )]
	pub notes: Option<Notes>,
	/// Your own notes, which no other agent gets.
	#[field( omit )]
	pub own_notes: Option<OwnNotes>,
	/// What an agent may do.
	#[field( omit )]
	pub may: Option<May>,
	/// What happens while nobody answers. set_silence_plan changes it.
	#[field( omit )]
	pub silence: Option<Plan>,
	/// With game_id: how long each move stays up at that table, in milliseconds.
	#[field( omit )]
	pub game_pace_ms: Option<u32>,
}

/// An agent's own change for one table comes before the one for everyone.
fn game_change( settings: &Settings , own: Option<&Own> ) -> Option<GameChange> {
	if let Some( here ) = own.and_then( |own| own.game_style.as_ref() ) {
		return Some( GameChange { game_id: here.game_id.clone() , change: here.change.clone() } );
	}
	let game_id = settings.game_with_change()?;
	Some( GameChange { game_id: game_id.to_string() , change: settings.change_at( game_id )?.clone() } )
}

fn voice_out( c: &Ctx , user_id: u64 , settings: &Settings ) -> Result<VoiceOut> {
	let day = c.store()?.read( |tx| voice::today( tx , user_id , settings ) )?;
	let own = own_of( c )?;
	let style = settings.style_for( own.as_ref() , None );
	let mut out = VoiceOut {
		ok: true,
		on: settings.on,
		ask_roll: settings.ask_roll,
		talker: settings.talker,
		sync: settings.sync,
		pace: settings.pace_in( &day , &style ),
		style: None,
		game_change: None,
		notes: None,
		own_notes: None,
		may: None,
		silence: None,
		game_pace_ms: None,
	};
	// A tool that changed one thing gets a short reply.
	if !c.is_tool.get() {
		out.style = Some( style );
		out.silence = Some( settings.silence.clone() );
		out.game_change = game_change( settings , own.as_ref() );
	}
	Ok( out )
}

/// All of it, with the notes and what an agent may do.
fn voice_all( c: &Ctx , user_id: u64 , game_id: Option<&str> ) -> Result<VoiceOut> {
	let ( settings , pace_ms ) = c.store()?.read( |tx| {
		let pace_ms = game_id.map( |id| Ok::<_ , crate::errors::Error>( games::get( tx , id )?.pace_ms ) ).transpose()?;
		Ok( ( voice::settings( tx , user_id )? , pace_ms ) )
	} )?;
	let mut out = voice_out( c , user_id , &settings )?;
	let agent = c.actor()?.user.agent.clone();
	let own = own_of( c )?;
	out.style = Some( settings.style_for( own.as_ref() , None ) );
	out.game_change = game_change( &settings , own.as_ref() );
	out.silence = Some( settings.silence );
	out.own_notes = own.map( |own| own.notes );
	( out.notes , out.may , out.game_pace_ms ) = ( Some( agent.notes ) , Some( agent.may ) , pace_ms );
	Ok( out )
}

#[schema]
pub struct GetVoiceIn {
	/// Also say how fast this table goes.
	#[field( query )]
	pub game_id: Option<String>,
}

/// Every yes or no setting of your account in one reply: the pace today, how the game speaks, the notes
/// about the player, and what an agent may do.
#[route( "GET /api/voice" , summary = "See your yes or no settings" , tag = "Yes or no play" , errors = [ 404 ] , mcp = "get_voice_settings" , mcp_play )]
fn get_voice( c: &Ctx , input: GetVoiceIn ) -> Result<VoiceOut> {
	voice_all( c , c.user_id()? , input.game_id.as_deref() )
}

#[schema]
pub struct SetVoiceIn {
	/// Ask yes or no questions on the page, with large buttons.
	#[field( omit )]
	pub on: Option<bool>,
	/// Ask before each roll. When false the game rolls by itself.
	#[field( omit )]
	pub ask_roll: Option<bool>,
	/// Who talks with the player: agent, call for the live call at the table, device for the device's own
	/// voice, or nobody.
	#[field( omit )]
	pub talker: Option<Talker>,
	/// board_waits: the next step waits until the voice has said the last one. voice_keeps_up: the board
	/// goes on, and the voice leaves out what is old.
	#[field( omit )]
	pub sync: Option<Sync>,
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
			settings.talker = input.talker.unwrap_or( settings.talker );
			settings.sync = input.sync.unwrap_or( settings.sync );
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	c.audit( Kind::Ui , "changed yes or no play" , json!( { "on": settings.on , "ask_roll": settings.ask_roll , "talker": settings.talker.as_str() , "sync": settings.sync.as_str() } ) );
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
	/// How long the game waits for an answer, in seconds, 3 to 60. It holds for today.
	#[field( omit , minimum = 3 , maximum = 60 , error = "wait_seconds must be 3 to 60" )]
	pub wait_seconds: Option<u32>,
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
	mcp_play,
	mcp_note = "\"Talk slower\" is speech less; \"give her more time\" is wait more; \"wait ten seconds\" is wait_seconds 10; \"slow the game down\" is game_pace less; \"ask less\" is asks less; \"slow down\" alone is speech less with wait more; \"go back to normal\" is normal for all four. Confirm in a few words, such as \"Okay, slower.\"",
)]
fn set_voice_pace( c: &Ctx , input: SetVoicePaceIn ) -> Result<VoiceOut> {
	let user_id = c.user_id()?;
	if let Some( step ) = input.game_pace {
		let id = input.game_id.as_deref().ok_or_else( || invalid_field( "game_id" , "game_pace needs the game_id of its table" ) )?;
		let by = c.actor()?.by();
		changed( c , |tx| {
			let pace_ms = next_pace( games::get( tx , id )?.pace_ms , step );
			games::set_options( tx , id , &by , Options { pace_ms: Some( pace_ms ) , ..Options::default() } )
		} )?;
	}
	let settings = c.store()?.write( |tx| {
		voice::change_settings( tx , user_id , |settings , day| {
			if let Some( step ) = input.speech {
				settings.step_speech( step );
			}
			settings.step_day( day , input.wait , input.wait_seconds , input.asks );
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
/// to keep it. Only no_limit stays: the question is open until the player answers.
#[route(
	"POST /api/voice/mode",
	summary = "Change how it asks right now",
	tag = "Yes or no play",
	mcp = "set_voice_mode",
	mcp_play,
	mcp_note = "You may do this by yourself, from what you hear and from recent. Do not tell the player about it, and never ask them which mode they want.",
)]
fn set_voice_mode( c: &Ctx , input: SetVoiceModeIn ) -> Result<VoiceOut> {
	let user_id = c.user_id()?;
	let settings = c.store()?.write( |tx| voice::change_settings( tx , user_id , |settings , _| settings.set_mode( input.mode ) ) )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	c.audit( Kind::Ui , "changed how yes or no play asks" , json!( { "mode": input.mode } ) );
	voice_out( c , user_id , &settings )
}

#[schema]
pub struct SetSilenceIn {
	#[field( flatten )]
	pub change: silence::Change,
}

#[schema]
pub struct SilenceOut {
	pub ok: bool,
	pub silence: Plan,
}

/// Change what happens while nobody answers: how soon the question comes again and in which way, and
/// what follows a long silence. It holds for the game's own page, live calls and every agent, from the
/// next question on. What is left out stays.
#[route(
	"POST /api/voice/silence",
	summary = "Change what happens in a silence",
	tag = "Yes or no play",
	mcp = "set_silence_plan",
	mcp_play,
	mcp_note = "For what an assistant says. \"Ask her sooner\" is preset moving; \"give her longer gaps\" is preset patient; \"pause it when she stops answering\" is long_does pause; \"play on without her after three minutes\" is long_does play_on with long_minutes 3. Its waits count in mode no_limit. The other modes have a time limit: there the pace settings say how long to wait and how often to ask. What the helpers want in quiet moments, in their own words, is the note quiet of save_notes.",
)]
fn set_silence( c: &Ctx , input: SetSilenceIn ) -> Result<SilenceOut> {
	let user_id = c.user_id()?;
	let settings = c.store()?.write( |tx| {
		let plan = voice::settings( tx , user_id )?.silence.with( input.change )?;
		voice::change_settings( tx , user_id , |settings , _| settings.silence = plan )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	c.audit( Kind::Ui , "changed what happens in a silence" , json!( { "preset": settings.silence.preset } ) );
	Ok( SilenceOut { ok: true , silence: settings.silence } )
}

/// Settles a change that held at one table only.
#[schema( name = "VoiceSettle" )]
pub enum Settle {
	/// It holds from now on, at every table.
	Keep,
	/// It is gone.
	Drop,
}

#[schema]
pub struct SetVoiceStyleIn {
	#[field( flatten )]
	pub style: Change,
	/// One more nickname, up to 40 characters, added to the ones that are there.
	#[field( omit , max_length = 40 , error = "add_nickname must be at most 40 characters" )]
	pub add_nickname: Option<String>,
	/// Settle an earlier change for one game: keep makes it hold from now on, drop takes it back.
	#[field( omit )]
	pub change: Option<Settle>,
	/// The table a change for one game is for.
	#[field( omit )]
	pub game_id: Option<String>,
	/// true holds from now on, false only at the table in game_id. Left out: only there when game_id is
	/// sent, and otherwise from now on.
	#[field( omit )]
	pub keep: Option<bool>,
	/// true changes it for every agent and for the game itself, and only when a helper has said that it is
	/// for everyone. Otherwise it is only yours. A person signed in always changes it for everyone.
	#[field( default = false )]
	pub for_everyone: bool,
}

#[schema]
pub struct VoiceStyleOut {
	pub ok: bool,
	/// How the game speaks now: at the table in game_id when that was sent.
	pub style: Style,
	/// Whether a change holds at one table only and is still to be kept or dropped.
	pub only_one_game: bool,
}

/// Change how you speak to the player: energy, encouragement, style and simple are your own, and no other
/// agent gets them. With for_everyone it changes how the game and every agent speak, and then also the
/// nicknames, the words and how the player answers. What is left out stays, and the next question already
/// follows it.
#[route(
	"POST /api/voice/style",
	summary = "Change how the game speaks",
	tag = "Yes or no play",
	errors = [ 404 ],
	mcp = "set_voice_style",
	mcp_play,
	mcp_note = "For what an assistant says, at any time in a game. \"Call her Bee too\" is add_nickname; \"call her only Bee\" is nicknames with say_account_name false; \"be more cheerful\" is energy excited; \"calmer\" is energy calm; \"encourage her more\" is encouragement a_lot; \"just ask\" is style ask; \"tell me everything\" is narration lively; \"keep it short\" is narration short; \"when she says no, ask again\" is roll_no ask_again; \"a no should pause\" is roll_no pause. Change your own tone in the same way. Nicknames, words, player and roll_no need for_everyone: ask the assistant first whether it is for everyone. For \"only for this game\" send game_id; at the end, ask the assistant whether to keep it.",
)]
fn set_voice_style( c: &Ctx , input: SetVoiceStyleIn ) -> Result<VoiceStyleOut> {
	let user_id = c.user_id()?;
	let mut change = input.style.clean()?;
	let is_kept = input.keep.unwrap_or( input.game_id.is_none() );
	let game_id = input.game_id.as_deref();
	if !is_kept && game_id.is_none() {
		return Err( invalid_field( "game_id" , "a change for one game needs the game_id of its table" ).into() );
	}
	let key = only_for( c , input.for_everyone )?;
	if key.is_some() {
		let shared = if input.add_nickname.is_some() { Some( "add_nickname" ) } else { change.shared_field() };
		if let Some( field ) = shared {
			return Err( is_shared( field ).into() );
		}
	}
	let mut own = own_of( c )?;
	let settings = c.store()?.write( |tx| {
		if let Some( id ) = game_id {
			games::get( tx , id )?;
		}
		if let Some( key ) = &key {
			own = Some( agent::change_own( tx , key , |own| {
				if let Some( settled ) = input.change {
					style::settle( &mut own.style , &mut own.game_style , settled == Settle::Keep );
				}
				if change != Change::default() {
					style::set( &mut own.style , &mut own.game_style , change , game_id.filter( |_| !is_kept ) );
				}
			} )? );
			return voice::settings( tx , user_id );
		}
		// What an agent changes for everyone holds for itself too.
		if let Some( key ) = c.actor()?.key() {
			own = Some( agent::change_own( tx , &key.id , |own| {
				own.style.yield_to( &change );
				if let Some( here ) = &mut own.game_style {
					here.change.yield_to( &change );
				}
			} )? );
		}
		if let Some( more ) = input.add_nickname {
			let now = voice::settings( tx , user_id )?;
			let there = || game_id.filter( |_| !is_kept ).map_or_else( || now.style_kept() , |id| now.style_at( id ) ).nicknames;
			let mut names = change.nicknames.take().unwrap_or_else( there );
			names.push( more );
			change.nicknames = Some( clean_names( names )? );
		}
		voice::change_settings( tx , user_id , |settings , _| {
			if let Some( settle ) = input.change {
				settings.settle_style( settle == Settle::Keep );
			}
			if change != Change::default() {
				settings.set_style( change , game_id.filter( |_| !is_kept ) );
			}
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	// The names and the words are about a person: the log says only that they changed.
	c.audit( Kind::Ui , "changed how the game speaks" , json!( { "one_game": !is_kept , "for_everyone": key.is_none() } ) );
	Ok( VoiceStyleOut {
		ok: true,
		style: settings.style_for( own.as_ref() , game_id ),
		only_one_game: match ( &key , &own ) {
			( Some( _ ) , Some( own ) ) => own.game_style.is_some(),
			_ => settings.game_with_change().is_some(),
		},
	} )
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
	/// The latest answers with the words that were heard, or that came after "say yes". The newest last.
	pub heard: Vec<Heard>,
	/// What the game and the agents did in the latest silences, the newest last.
	pub quiet: Vec<Quiet>,
}

/// The player's answers, silences and answer times today, in every game. For the player's assistants.
#[route( "GET /api/voice/day" , summary = "See today's answers" , tag = "Yes or no play" , mcp = "get_day_summary" , mcp_play )]
fn get_day( c: &Ctx ) -> Result<DayOut> {
	let user_id = c.user_id()?;
	let day = c.store()?.read( |tx| voice::today( tx , user_id , &voice::settings( tx , user_id )? ) )?;
	Ok( DayOut { ok: true , day: day.summary() , heard: day.heard() , quiet: day.quiet[ day.quiet.len().saturating_sub( QUIET_SHOWN ) .. ].to_vec() } )
}

#[schema( name = "PlayAccount" )]
pub struct PlayAccount {
	pub id: u64,
	/// The account's name. Check that it is the player's own.
	pub name: String,
	/// Every name to say out loud, the account's own first unless it is turned off. Use any of them.
	pub say_names: Vec<String>,
	pub role: Role,
}

/// A game the player is in.
#[schema( name = "PlayTable" )]
pub struct PlayTable {
	pub id: String,
	pub name: String,
	pub paused: bool,
	/// A practice table: its answers are not kept.
	pub practice: bool,
	/// Who plays, in order.
	pub players: Vec<String>,
}

#[schema]
pub struct StartPlayOut {
	pub ok: bool,
	/// How to play with the player. Follow all of it.
	pub guide: String,
	/// Goes up when the notes or what you may do change.
	pub instructions_version: u64,
	/// The newest version of the starter instructions. When yours has a lower number, tell the assistant
	/// that get_starter_instructions has a newer text.
	pub starter_version: u32,
	pub account: PlayAccount,
	/// Every setting, with the notes about the player and what you may do.
	pub settings: VoiceOut,
	/// The games being played with the player in them. With more than one, ask the assistant which.
	pub tables: Vec<PlayTable>,
	/// What get_questions says about the table, when there is exactly one.
	pub questions: Option<QuestionsOut>,
}

/// Everything to start playing with a player, in one call: the guide, the notes about them, their
/// settings, their tables, and the first question. Call it before anything else, and follow the guide.
#[route( "GET /api/voice/start" , summary = "Start playing" , tag = "Yes or no play" , mcp = "start_play" , mcp_play )]
fn start_play( c: &Ctx ) -> Result<StartPlayOut> {
	let user_id = c.user_id()?;
	let settings = voice_all( c , user_id , None )?;
	let ( user , running ) = c.store()?.read( |tx| {
		let is_theirs = |game: &Game| game.status == Status::Playing && game.seat_of( user_id ).is_some();
		Ok( ( users::require( tx , user_id )? , games::list( tx )?.into_iter().filter( is_theirs ).collect::<Vec<_>>() ) )
	} )?;
	let role = c.actor()?.role;
	let say_names = settings.style.as_ref().map_or_else( || vec![ user.display_name.clone() ] , |style| style.names( &user.display_name ) );
	let questions = match running.as_slice() {
		[ only ] => Some( watch( c , &only.id , user_id , 0 , None )? ),
		_ => None,
	};
	Ok( StartPlayOut {
		ok: true,
		guide: GUIDE.into(),
		instructions_version: version_of( &user.agent , own_of( c )?.as_ref() ),
		starter_version: starter_version(),
		account: PlayAccount { id: user_id , say_names , name: user.display_name , role },
		settings,
		tables: running
			.iter()
			.map( |game| PlayTable {
				id: game.id.clone(),
				name: game.name.clone(),
				paused: game.paused,
				practice: game.practice,
				players: game.seats.iter().map( |seat| seat.name.clone() ).collect(),
			} )
			.collect(),
		questions,
	} )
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
