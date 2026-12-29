//! The words of yes or no play, from the `voice` and `log` sections of
//! language.yaml. The page says log lines itself (static/js/words.js) from the
//! same texts.

use macros::schema;
use serde_json::Value;

use super::Day;
use super::silence::{ Does , Plan , Prompt , Prompts , Step };
use super::style::{ Encouragement , Energy , Manner , Narration , Style };
use crate::engine::board::Kind;
use crate::engine::{ LogEntry , Phase , State };
use crate::language::{ Language , fill };

/// The most wordings a question may have in one manner.
const WORDINGS: usize = 5;
/// How many other ways to ask come with a question.
const OTHERS: usize = 5;
/// With `mix`, one first question in so many is not a plain one.
const MIX_SOME: usize = 4;
const MIX_A_LOT: usize = 2;

/// One way to put a question.
#[schema( name = "VoiceAsk" )]
pub struct Ask {
	pub text: String,
	/// ask, lead, remind or cheer.
	pub style: Manner,
	/// Whether it has "say yes" in it. Send prompted with a yes that came after it.
	pub prompts_yes: bool,
}

/// The texts of one choice, the first to ask first.
pub struct Asked {
	pub asks: Vec<Ask>,
	pub reason: String,
}

/// The wordings of a kind of question in language.yaml, by manner. A wording's
/// number is its place here, from 1.
fn wordings( language: &Language , kind: &str ) -> Vec<( Manner , String )> {
	let of = |manner: Manner| {
		let keys = ( 1..=WORDINGS ).map( move |n| format!( "voice.{kind}.{manner}_{n}" ) );
		keys.take_while( |key| !language.get( key ).is_empty() ).map( move |key| ( manner , key ) )
	};
	[ Manner::Ask , Manner::Lead , Manner::Remind , Manner::Cheer ].into_iter().flat_map( of ).collect()
}

/// Which wordings to use for the next question of a kind, the first ask
/// first. `practice` is the game's version at a table that keeps no answers.
pub fn order( language: &Language , kind: &str , style: &Style , day: &Day , practice: Option<u64> ) -> Vec<usize> {
	let all = wordings( language , kind );
	let of = |manner: Manner| -> Vec<usize> { ( 1..=all.len() ).filter( |n| all[ n - 1 ].0 == manner ).collect() };
	// Where the answer is a real choice, nothing may lean toward one.
	let is_plain = kind != "roll" || style.encouragement == Encouragement::None;
	let manners: Vec<Manner> = match style.style {
		_ if is_plain => vec![ Manner::Ask ],
		Manner::Mix => vec![ Manner::Ask , Manner::Lead , Manner::Remind , Manner::Cheer ],
		Manner::Ask => vec![ Manner::Ask ],
		other => vec![ other , Manner::Ask ],
	};
	let asked = practice.map_or_else( || day.asked( kind ) , |version| version as usize );
	let every = if style.encouragement == Encouragement::ALot { MIX_A_LOT } else { MIX_SOME };
	let start = if manners.len() == 4 && asked % every == every - 1 { 1 + asked / every % 3 } else { 0 };
	let among = of( manners[ start ] );
	let first = match practice {
		_ if among.is_empty() => return Vec::new(),
		Some( _ ) => among[ asked % among.len() ],
		None => day.wording( kind , &among ),
	};
	// Then one manner after the other, so that no two in a row are alike.
	let mut left: Vec<Vec<usize>> = manners.iter().map( |manner| of( *manner ).into_iter().filter( |n| *n != first ).collect() ).collect();
	let mut order = vec![ first ];
	let mut at = start;
	while order.len() <= OTHERS && left.iter().any( |rest| !rest.is_empty() ) {
		at = ( at + 1 ) % left.len();
		if !left[ at ].is_empty() {
			order.push( left[ at ].remove( 0 ) );
		}
	}
	order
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

/// A calm voice has no exclamation marks. The words an assistant wrote stay.
fn toned( text: &str , style: &Style ) -> String {
	if style.energy == Energy::Calm { text.replace( '!' , "." ) } else { text.to_string() }
}

/// The texts `{prefix}_1` to `{prefix}_5` that there are.
fn numbered<'a>( language: &'a Language , prefix: &str ) -> Vec<&'a str> {
	( 1..=WORDINGS ).map( |n| language.get( &format!( "{prefix}_{n}" ) ) ).take_while( |text| !text.is_empty() ).collect()
}

/// What the game says to an answer, or nothing when it is not to praise. A yes
/// has its kind of question and the game's version, which picks the words.
pub fn praise( language: &Language , style: &Style , name: &str , yes: Option<( &str , u64 )> ) -> String {
	if style.encouragement == Encouragement::None {
		return String::new();
	}
	if let Some( ( kind , version ) ) = yes.filter( |_| style.praise.is_empty() ) {
		let pick = |texts: Vec<&str>| texts.get( version as usize % texts.len().max( 1 ) ).copied().unwrap_or_default().to_string();
		let hooray = pick( numbered( language , &format!( "voice.hooray.{}" , style.energy ) ) );
		let roll = if kind == "roll" { pick( numbered( language , "voice.hooray.roll" ) ) } else { String::new() };
		let text = fill( &toned( &format!( "{hooray} {roll}" ) , style ) , &[ ( "name" , name ) ] );
		return text.trim().to_string();
	}
	let own = language.get( &format!( "voice.praise.{}" , style.energy ) );
	fill( if style.praise.is_empty() { own } else { &style.praise } , &[ ( "name" , name ) ] )
}

/// What stands in the braces of a question about one move.
struct Filling( Vec<( &'static str , String )> );

impl Filling {
	fn of( language: &Language , state: &State , at: Option<usize> , style: &Style ) -> Filling {
		let seat = state.turn;
		let here = at.unwrap_or( state.players[ seat ].at );
		let me = name( state , seat );
		let hello = if style.hello.is_empty() { toned( language.get( "voice.hello" ) , style ) } else { style.hello.clone() };
		let hello = fill( &hello , &[ ( "name" , me ) ] );
		let turn = language.get( "voice.turn" );
		// A hello of their own may already say whose turn it is.
		let said = hello.to_lowercase().contains( turn.trim_end_matches( '!' ).to_lowercase().as_str() );
		let turn = if said { String::new() } else { toned( turn , style ) };
		let rival = state.owners[ here ].filter( |owner| *owner != seat );
		Filling( vec![
			( "name" , me.to_string() ),
			( "hello" , hello ),
			( "turn" , turn ),
			( "space" , space( state , here ).to_string() ),
			( "price" , state.park.price( here ).to_string() ),
			( "cash" , state.players[ seat ].cash.to_string() ),
			( "free" , next_free( state , here ).map_or( "" , |at| space( state , at ) ).to_string() ),
			( "twin" , twin_of( state , here ).map_or( "" , |at| space( state , at ) ).to_string() ),
			( "rival" , rival.map_or( "" , |seat| name( state , seat ) ).to_string() ),
		] )
	}

	fn say( &self , text: &str ) -> String {
		let params: Vec<( &str , &str )> = self.0.iter().map( |( name , value )| ( *name , value.as_str() ) ).collect();
		fill( text , &params ).split_whitespace().collect::<Vec<_>>().join( " " )
	}
}

/// The next stall nobody has that one roll can reach.
fn next_free( state: &State , here: usize ) -> Option<usize> {
	let around = state.park.spaces().len();
	( 1..=6 ).map( |step| ( here + step ) % around ).find( |at| state.park.price( *at ) > 0 && state.owners[ *at ].is_none() )
}

fn is_prompt( language: &Language , text: &str ) -> bool {
	text.to_lowercase().contains( language.get( "voice.say_yes" ) )
}

/// An assistant's own question for a kind of move, or empty.
fn own_words<'a>( style: &'a Style , kind: &str ) -> &'a str {
	match kind {
		"roll" => &style.ask_roll_words,
		"place" => &style.ask_place_words,
		_ => "",
	}
}

/// The question about one move, which is roll, buy or a space for a free
/// stall. The names in `state` are the ones to say.
pub fn question( language: &Language , state: &State , kind: &str , at: Option<usize> , style: &Style , order: &[ usize ] ) -> Asked {
	let seat = state.turn;
	let here = at.unwrap_or( state.players[ seat ].at );
	let is_pair = twin_of( state , here ).is_some_and( |twin| state.owners[ twin ] == Some( seat ) );
	let why = match kind {
		"roll" => if next_free( state , here ).is_some() { "reason_free" } else { "reason" },
		"buy" if state.park.price( here ) >= state.players[ seat ].cash => "reason_last",
		"buy" if is_pair => "reason_pair",
		"place" if state.owners[ here ].is_some_and( |owner| owner != seat ) => "reason_rival",
		_ => "reason",
	};
	let filling = Filling::of( language , state , at , style );
	let own = own_words( style , kind );
	let own = if own.is_empty() || own.contains( "{name}" ) || kind != "roll" { own.to_string() } else { format!( "{{hello}} {{turn}} {own}" ) };
	let all = wordings( language , kind );
	let mut asks: Vec<Ask> = Vec::new();
	for ( manner , key ) in order.iter().filter_map( |n| all.get( n - 1 ) ) {
		let text = if *manner == Manner::Ask && !own.is_empty() { filling.say( &own ) } else { filling.say( &toned( language.get( key ) , style ) ) };
		if asks.iter().all( |ask| ask.text != text ) {
			let prompts_yes = is_prompt( language , &text );
			asks.push( Ask { text , style: *manner , prompts_yes } );
		}
	}
	// Rolling needs no reason, and one more fact is one too many.
	let reason = if style.simple && kind == "roll" { String::new() } else { filling.say( &toned( language.get( &format!( "voice.{kind}.{why}" ) ) , style ) ) };
	Asked { asks , reason }
}

/// What to say while the question about one move stays without an answer.
/// Every text ends with that question, so that a yes always means one thing.
pub fn prompts( language: &Language , state: &State , kind: &str , at: Option<usize> , style: &Style , asked: &Asked , plan: &Plan , usual_ms: u32 ) -> Prompts {
	let filling = Filling::of( language , state , at , style );
	let is_roll = kind == "roll";
	let own = own_words( style , kind );
	let short = if own.is_empty() || own.contains( "{name}" ) { toned( language.get( &format!( "voice.check_in.{kind}" ) ) , style ) } else { own.to_string() };
	let short = filling.say( &short );
	// Where the answer is a real choice, nothing may lean toward one.
	let cheers: Vec<String> = if !is_roll || style.encouragement == Encouragement::None || style.style == Manner::Ask {
		Vec::new()
	} else {
		wordings( language , kind ).iter().filter( |( manner , _ )| *manner == Manner::Cheer ).map( |( _ , key )| filling.say( &toned( language.get( key ) , style ) ) ).collect()
	};
	let starts_of = |prefix: &str| -> Vec<String> { numbered( language , prefix ).into_iter().map( |text| filling.say( &toned( text , style ) ) ).collect() };
	let starts = starts_of( "voice.check_in.start" );
	let pick = |among: &[ String ] , turn: usize| among.get( turn % among.len().max( 1 ) ).cloned();
	// The reminder to say yes is a cheer too: only where the others may be said.
	let yeses = if cheers.is_empty() { Vec::new() } else { starts_of( "voice.check_in.yes" ) };
	let heard: Vec<String> = starts_of( "voice.check_in.hear" )
		.into_iter()
		.enumerate()
		.map( |( turn , start )| format!( "{start} {short} {}" , pick( &yeses , turn ).unwrap_or_default() ).trim().to_string() )
		.collect();
	let first = asked.asks.first().map_or( String::new() , |ask| ask.text.clone() );
	let others: Vec<String> = asked.asks.iter().skip( 1 ).map( |ask| ask.text.clone() ).collect();
	let ( mut other , mut cheer , mut check ) = ( 0 , 0 , 0 );
	let next = |turn: &mut usize| {
		*turn += 1;
		*turn - 1
	};
	let mut text_of = |step: &Step| {
		let words = filling.say( &step.words );
		if step.does != Does::Note && !words.is_empty() && ( is_roll || !is_prompt( language , &words ) ) {
			return if words.contains( '?' ) { words } else { format!( "{words} {short}" ) };
		}
		match step.does {
			Does::Note => String::new(),
			Does::Again => first.clone(),
			Does::Cheer if !cheers.is_empty() => pick( &cheers , next( &mut cheer ) ).unwrap_or_default(),
			Does::CheckIn => format!( "{} {short}" , pick( &starts , next( &mut check ) ).unwrap_or_default() ).trim().to_string(),
			Does::OtherWords | Does::Cheer => pick( &others , next( &mut other ) ).unwrap_or_else( || first.clone() ),
		}
	};
	let mut prompt = |step: &Step , after_ms: u32| {
		let text = text_of( step );
		Prompt { after_ms , does: step.does , prompts_yes: is_prompt( language , &text ) , text }
	};
	let mut steps: Vec<Prompt> = plan.steps.iter().map( |step| prompt( step , step.after_seconds.map_or( usual_ms , |after| after * 1_000 ) ) ).collect();
	if let Some( first ) = steps.iter_mut().find( |prompt| prompt.does.asks() ).filter( |_| !asked.reason.is_empty() ) {
		first.text = format!( "{} {}" , asked.reason , first.text );
	}
	// Three times round, each in other words where there are some.
	let rounds = plan.rounds();
	let repeat = ( 0..3 ).flat_map( |_| rounds.iter() ).map( |step| prompt( step , plan.repeat_seconds * 1_000 ) ).collect();
	Prompts {
		steps,
		repeat,
		heard_prompts_yes: heard.iter().any( |text| is_prompt( language , text ) ),
		heard,
		long_ms: plan.long_minutes * 60_000,
		long_every_ms: plan.long_every_seconds * 1_000,
		long_does: plan.long_does,
		hold_ms: plan.hold_seconds * 1_000,
		backup: plan.backup,
	}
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

/// A sentence or two about one line of the log.
pub struct Said {
	/// The line's number.
	pub line: u64,
	/// The version of the move it belongs to.
	pub version: u64,
	pub text: String,
}

/// Of news that comes all at once, only so many of the last moves are told
/// step by step. The ones before are told in short.
const STEP_BY_STEP: u64 = 3;
/// The most wordings a small comment has.
const COMMENTS: usize = 5;
/// One move of the others in so many gets a comment.
const COMMENT_EVERY: u64 = 2;

/// What happened after version `since` and up to `until` that is worth
/// hearing, for the player in `seat`: one text for each step, in order.
pub fn happened( language: &Language , state: &State , seat: usize , style: &Style , since: u64 , until: u64 ) -> Vec<Said> {
	let news: Vec<&LogEntry> = state.log.iter().filter( |entry| entry.v > since && entry.v <= until ).collect();
	let mut said = Vec::new();
	for of_move in news.chunk_by( |one , next| one.v == next.v ) {
		let version = of_move[ 0 ].v;
		let is_short = style.narration == Narration::Short || version + STEP_BY_STEP <= until;
		// Of a move told in short: the roll, and the one thing that came of it.
		let main = of_move.iter().filter_map( |entry| weight( entry ).map( |weight| ( weight , entry.n ) ) ).min().map( |( _ , line )| line );
		let mut comment = if is_short { None } else { comment( language , state , seat , style , of_move ) };
		let mut texts: Vec<Said> = Vec::new();
		for entry in of_move {
			if is_short && !( always( entry ) || entry.kind == "rolled" || main == Some( entry.n ) ) {
				continue;
			}
			let mut text = tell( language , state , seat , style , is_short , entry );
			if text.is_empty() {
				continue;
			}
			let is_mine = entry.seat == Some( seat ) && entry.kind == "rolled";
			if is_mine && style.energy == Energy::Excited && style.encouragement != Encouragement::None {
				text = format!( "{} {text}" , language.get( "voice.tell.cheer" ) );
			}
			if comment.as_ref().is_some_and( |( line , _ )| *line == entry.n ) {
				text = format!( "{text} {}" , comment.take().map( |( _ , words )| words ).unwrap_or_default() );
			}
			texts.push( Said { line: entry.n , version , text: toned( &text , style ) } );
		}
		said.append( &mut texts );
	}
	said
}

pub fn joined( said: &[ Said ] ) -> String {
	said.iter().map( |said| said.text.as_str() ).collect::<Vec<_>>().join( " " )
}

/// How much a line of a move matters: of a move told in short only the first
/// one is said. `None` is never the one.
fn weight( entry: &LogEntry ) -> Option<usize> {
	const KINDS: [ &str; 13 ] = [
		"short" , "bought" , "free_stall" , "card" , "again" , "passed_up" , "too_dear" , "well" , "paid_rent" , "pocket_money" , "show" , "puddle" , "own_stall",
	];
	match entry.kind.as_str() {
		"moved" if entry.args[ "carried" ] == true => Some( 7 ),
		"well" if entry.args[ "amount" ].as_u64().unwrap_or( 0 ) == 0 => None,
		kind => KINDS.iter().position( |known| *known == kind ),
	}
}

/// What is told however short the telling is.
fn always( entry: &LogEntry ) -> bool {
	[ "finished" , "ended" , "undo" , "redo" , "back" , "late" , "restarted" ].contains( &entry.kind.as_str() )
}

/// A space's name as it is said: "the Water Slide", but "Chance".
fn the( language: &Language , state: &State , at: usize ) -> String {
	let name = space( state , at );
	match state.park.spaces().get( at ).map( |space| &space.kind ) {
		Some( Kind::Gate | Kind::Surprise | Kind::Well ) | None => name.to_string(),
		_ => fill( language.get( "voice.tell.the" ) , &[ ( "space" , name ) ] ),
	}
}

/// One line of the log, as a voice says it to the player in `seat`, or empty.
fn tell( language: &Language , state: &State , seat: usize , style: &Style , is_short: bool , entry: &LogEntry ) -> String {
	let number = |key: &str| entry.args.get( key ).and_then( Value::as_u64 ).map( |number| number as usize );
	let is_me = entry.seat == Some( seat );
	let amount = number( "amount" ).unwrap_or( 0 );
	let kind = match entry.kind.as_str() {
		"moved" if entry.args[ "carried" ] == true => "carried",
		"card" if number( "go_to" ).is_some() => "card_go",
		// The question about it says so itself.
		"card" if is_me && state.phase == Phase::Choose && entry.v == state.version => if is_short { return String::new() } else { "card" },
		"card" => "card_stall",
		"paid_rent" if number( "to" ) == Some( seat ) => "paid_me",
		"free_stall" if number( "replaced" ) == Some( seat ) => "took_mine",
		"free_stall" if number( "replaced" ).is_some() => "took",
		"well" if amount == 0 => "well_empty",
		"finished" => return finished( language , state , seat , entry ),
		_ if always( entry ) => return line( language , entry , state ),
		kind => kind,
	};
	let who = if is_me { "me" } else { "other" };
	let key = format!( "voice.tell.{who}.{kind}" );
	let full = format!( "{key}_full" );
	let text = if style.simple || is_short || language.get( &full ).is_empty() { language.get( &key ) } else { language.get( &full ) };
	let at = number( "space" ).or_else( || number( "go_to" ) ).or_else( || number( "to" ).filter( |_| entry.kind == "moved" ) );
	let person = |key: &str| number( key ).map_or( "" , |seat| name( state , seat ) );
	let die = number( "die" ).map_or( "" , |die| language.get( &format!( "voice.numbers.n{die}" ) ) );
	fill(
		text,
		&[
			( "name" , entry.seat.map_or( "" , |seat| name( state , seat ) ) ),
			( "die" , die ),
			( "space" , &at.map( |at| the( language , state , at ) ).unwrap_or_default() ),
			( "to" , if entry.kind == "paid_rent" { person( "to" ) } else { "" } ),
			( "rival" , person( "replaced" ) ),
			( "amount" , &amount.to_string() ),
		],
	)
}

fn finished( language: &Language , state: &State , seat: usize , entry: &LogEntry ) -> String {
	let winners: Vec<usize> = entry.args[ "winners" ].as_array().map( |all| all.iter().filter_map( Value::as_u64 ).map( |seat| seat as usize ).collect() ).unwrap_or_default();
	let names: Vec<&str> = winners.iter().map( |seat| name( state , *seat ) ).collect();
	let key = if winners == [ seat ] { "voice.tell.you_won" } else { "voice.tell.won" };
	fill( language.get( key ) , &[ ( "names" , &list( language , &names ) ) ] )
}

/// A few happy words after the best line of a move, and that line's number.
/// They are about what has happened, and never about what to choose next.
fn comment( language: &Language , state: &State , seat: usize , style: &Style , of_move: &[ &LogEntry ] ) -> Option<( u64 , String )> {
	if style.encouragement == Encouragement::None {
		return None;
	}
	let is_good = |entry: &&&LogEntry| match entry.kind.as_str() {
		"bought" | "free_stall" => true,
		"well" => entry.args[ "amount" ].as_u64().unwrap_or( 0 ) > 0,
		"paid_rent" => entry.args[ "to" ].as_u64() == Some( seat as u64 ),
		_ => false,
	};
	let entry = of_move.iter().find( is_good )?;
	let took_mine = entry.args.get( "replaced" ).and_then( Value::as_u64 ) == Some( seat as u64 );
	let is_mine = entry.seat == Some( seat ) || entry.kind == "paid_rent";
	if took_mine || !is_mine && ( style.encouragement == Encouragement::Some || !entry.v.is_multiple_of( COMMENT_EVERY ) ) {
		return None;
	}
	let who = if is_mine { "mine" } else { "theirs" };
	let all: Vec<&str> = ( 1..=COMMENTS ).map( |n| language.get( &format!( "voice.tell.comment.{who}_{n}" ) ) ).take_while( |text| !text.is_empty() ).collect();
	let text = *all.get( entry.v as usize % all.len().max( 1 ) )?;
	Some( ( entry.n , fill( text , &[ ( "name" , entry.seat.map_or( "" , |seat| name( state , seat ) ) ) ] ) ) )
}

#[cfg( test )]
mod tests {
	use serde_json::json;

	use super::*;
	use crate::engine::{ Park , Rules , SeatInfo , SystemDice };
	use crate::models::voice::style::Change;

	fn language() -> Language {
		Language::embedded().unwrap()
	}

	fn game() -> State {
		let seat = |name: &str| SeatInfo { user_id: 0 , name: name.into() , character: "snail".into() , bot: false , level: String::new() };
		let mut state = State::new( &mut SystemDice , &[ seat( "Bee" ) , seat( "Biscuit" ) , seat( "Clover" ) ] , 100 , Park::standard() , Rules::Classic );
		state.turn = 0;
		state.log.clear();
		state
	}

	fn style( change: Change ) -> Style {
		change.decided()
	}

	fn ask( state: &State , kind: &str , at: Option<usize> , style: &Style , asked: u64 ) -> Asked {
		let language = language();
		question( &language , state , kind , at , style , &order( &language , kind , style , &Day::default() , Some( asked ) ) )
	}

	fn stall( state: &State ) -> usize {
		state.park.spaces().iter().position( |space| matches!( space.kind , Kind::Stall { .. } ) ).unwrap()
	}

	#[test]
	fn the_first_question_has_a_hello_the_turn_and_one_question() {
		let asked = ask( &game() , "roll" , None , &style( Change::default() ) , 0 );
		assert_eq!( asked.asks[ 0 ].text , "Hey Bee! Your turn! Do you want to roll? Want to roll the dice, Bee?" );
		assert_eq!( asked.reason , "" );
		let calm = ask( &game() , "roll" , None , &style( Change { energy: Some( Energy::Calm ) , ..Change::default() } ) , 0 );
		assert_eq!( calm.asks[ 0 ].text , "Hey Bee. Your turn. Do you want to roll? Want to roll the dice, Bee?" );
	}

	#[test]
	fn mixed_questions_are_mostly_plain_and_never_alike_twice() {
		let mixed = style( Change::default() );
		let first: Vec<Manner> = ( 0..12 ).map( |asked| ask( &game() , "roll" , None , &mixed , asked ).asks[ 0 ].style ).collect();
		assert_eq!( first.iter().filter( |manner| **manner == Manner::Ask ).count() , 9 );
		for asked in 0..12 {
			let asks = ask( &game() , "roll" , None , &mixed , asked ).asks;
			assert!( asks.len() == 1 + OTHERS && asks.windows( 2 ).all( |two| two[ 0 ].style != two[ 1 ].style ) );
			assert!( asks.iter().all( |ask| ask.prompts_yes == matches!( ask.style , Manner::Remind | Manner::Cheer ) ) );
		}
		let plain = style( Change { encouragement: Some( Encouragement::None ) , ..Change::default() } );
		assert!( ( 0..12 ).all( |asked| ask( &game() , "roll" , None , &plain , asked ).asks.iter().all( |ask| ask.style == Manner::Ask ) ) );
	}

	#[test]
	fn a_real_choice_is_never_led() {
		let state = game();
		let eager = style( Change { style: Some( Manner::Cheer ) , encouragement: Some( Encouragement::ALot ) , ..Change::default() } );
		for kind in [ "place" , "buy" ] {
			for asked in 0..8 {
				let asks = ask( &state , kind , Some( stall( &state ) ) , &eager , asked ).asks;
				assert!( asks.len() > 1 && asks.iter().all( |ask| ask.style == Manner::Ask && !ask.prompts_yes && ask.text.ends_with( '?' ) ) );
			}
		}
		assert_eq!( ask( &state , "roll" , None , &eager , 0 ).asks[ 0 ].style , Manner::Cheer );
	}

	fn quiet( state: &State , kind: &str , at: Option<usize> , style: &Style , plan: &Plan ) -> Prompts {
		let language = language();
		let asked = ask( state , kind , at , style , 0 );
		prompts( &language , state , kind , at , style , &asked , plan , 6_000 )
	}

	#[test]
	fn a_silence_is_filled_with_other_words_a_cheer_and_a_check_in() {
		let state = game();
		let style = style( Change::default() );
		let said = quiet( &state , "roll" , None , &style , &Plan::default() );
		assert_eq!( said.steps.iter().map( |prompt| ( prompt.after_ms , prompt.does ) ).collect::<Vec<_>>() , [ ( 6_000 , Does::OtherWords ) , ( 15_000 , Does::Cheer ) , ( 20_000 , Does::CheckIn ) ] );
		assert!( said.steps[ 1 ].prompts_yes && said.steps[ 1 ].text.contains( "You can do it" ) , "{}" , said.steps[ 1 ].text );
		assert_eq!( said.steps[ 2 ].text , "I'm still here, Bee! Let's keep playing. Want to roll?" );
		assert_eq!( said.heard , [ "I hear you, Bee! Want to roll? You can say yes, Bee!" , "I hear you! I'm listening, Bee! Want to roll? Just say yes, Bee!" ] );
		assert!( said.heard_prompts_yes );
		assert_eq!( ( said.repeat.len() , said.repeat[ 0 ].after_ms ) , ( 6 , 25_000 ) );
		assert_ne!( said.repeat[ 1 ].text , said.repeat[ 3 ].text , "a round is not the same as the one before" );
	}

	#[test]
	fn a_check_in_ends_with_the_open_question_and_never_leans() {
		let state = game();
		let at = stall( &state );
		let eager = style( Change { style: Some( Manner::Cheer ) , encouragement: Some( Encouragement::ALot ) , ..Change::default() } );
		let step = |does: Does , words: &str| Step { after_seconds: None , does , words: words.into() };
		let plan = Plan { steps: vec![ step( Does::Cheer , "Say yes, {name}!" ) , step( Does::CheckIn , "" ) , step( Does::Again , "Still with me, {name}." ) ] , ..Plan::default() };
		for ( kind , at ) in [ ( "buy" , None ) , ( "place" , Some( at ) ) ] {
			let said = quiet( &state , kind , at , &eager , &plan );
			for prompt in said.steps.iter().chain( &said.repeat ) {
				assert!( prompt.text.ends_with( '?' ) && !prompt.prompts_yes , "{}" , prompt.text );
				assert!( prompt.text.contains( space( &state , at.unwrap_or( state.players[ 0 ].at ) ) ) , "{}" , prompt.text );
			}
			assert!( !said.heard_prompts_yes && said.heard.iter().all( |text| text.ends_with( '?' ) ) , "{:?}" , said.heard );
		}
		let said = quiet( &state , "roll" , None , &eager , &plan );
		assert_eq!( said.steps[ 0 ].text , "Say yes, Bee! Want to roll?" );
		assert_eq!( said.steps[ 2 ].text , "Still with me, Bee. Want to roll?" );
	}

	#[test]
	fn a_note_says_nothing_and_a_plain_style_does_not_cheer() {
		let plan = Plan { steps: vec![ Step { after_seconds: Some( 9 ) , does: Does::Note , words: "Look".into() } , Step { after_seconds: None , does: Does::Cheer , words: String::new() } ] , ..Plan::default() };
		let plain = style( Change { style: Some( Manner::Ask ) , energy: Some( Energy::Calm ) , ..Change::default() } );
		let said = quiet( &game() , "roll" , None , &plain , &plan );
		assert_eq!( said.steps[ 0 ].text , "" );
		assert!( !said.steps[ 1 ].prompts_yes && !said.steps[ 1 ].text.contains( '!' ) , "{}" , said.steps[ 1 ].text );
		assert!( !said.heard_prompts_yes && said.heard[ 0 ] == "I hear you, Bee. Want to roll?" , "{:?}" , said.heard );
	}

	#[test]
	fn words_of_their_own_take_the_place_of_the_games() {
		let state = game();
		let own = style( Change { ask_roll_words: Some( "Shall we roll?".into() ) , ask_place_words: Some( "The {space}, {name}?".into() ) , hello: Some( "Hey {name}, it's your turn!".into() ) , ..Change::default() } );
		assert_eq!( ask( &state , "roll" , None , &own , 0 ).asks[ 0 ].text , "Hey Bee, it's your turn! Shall we roll?" );
		let at = stall( &state );
		assert_eq!( ask( &state , "place" , Some( at ) , &own , 0 ).asks[ 0 ].text , format!( "The {}, Bee?" , space( &state , at ) ) );
		assert_eq!( praise( &language() , &own , "Bee" , None ) , "I heard you!" );
	}

	#[test]
	fn rolling_is_asked_twice_in_one_go() {
		let own = style( Change { style: Some( Manner::Lead ) , ..Change::default() } );
		for asked in 0..6 {
			let asks = ask( &game() , "roll" , None , &own , asked ).asks;
			assert!( asks.iter().all( |ask| ask.text.matches( '?' ).count() == 2 && ask.text.contains( "Bee" ) ) );
		}
	}

	#[test]
	fn a_yes_is_cheered_and_never_says_yes_itself() {
		for energy in [ Energy::Calm , Energy::Warm , Energy::Excited ] {
			let style = style( Change { energy: Some( energy ) , ..Change::default() } );
			for version in 0..12 {
				let roll = praise( &language() , &style , "Bee" , Some( ( "roll" , version ) ) );
				assert!( roll.contains( "Bee" ) && roll.contains( "dice" ) && !roll.to_lowercase().contains( "yes" ) , "{roll}" );
				assert_eq!( roll.contains( '!' ) , energy != Energy::Calm , "{roll}" );
				assert!( !praise( &language() , &style , "Bee" , Some( ( "buy" , version ) ) ).contains( "dice" ) );
			}
		}
		let own = style( Change { praise: Some( "Super, {name}!".into() ) , ..Change::default() } );
		assert_eq!( praise( &language() , &own , "Bee" , Some( ( "roll" , 1 ) ) ) , "Super, Bee!" );
		let none = style( Change { encouragement: Some( Encouragement::None ) , ..Change::default() } );
		assert_eq!( praise( &language() , &none , "Bee" , Some( ( "roll" , 1 ) ) ) , "" );
	}

	/// The player lands on the well, two others play, one of them pays the
	/// player, and the player buys a stall. The version before all that.
	fn played( state: &mut State ) -> u64 {
		let at = stall( state );
		let mut version = |lines: &[ ( usize , &str , Value ) ]| {
			for ( seat , kind , args ) in lines {
				state.note( Some( *seat ) , kind , args.clone() );
			}
			state.version += 1;
		};
		version( &[ ( 0 , "rolled" , json!( { "die": 6 } ) ) , ( 0 , "moved" , json!( { "from": 0 , "to": at } ) ) , ( 0 , "well" , json!( { "amount": 4 } ) ) ] );
		version( &[ ( 1 , "rolled" , json!( { "die": 2 } ) ) , ( 1 , "moved" , json!( { "from": 0 , "to": at } ) ) , ( 1 , "show" , json!( { "space": at , "amount": 2 } ) ) ] );
		version( &[ ( 2 , "rolled" , json!( { "die": 5 } ) ) , ( 2 , "moved" , json!( { "from": 0 , "to": at } ) ) , ( 2 , "paid_rent" , json!( { "space": at , "to": 0 , "amount": 2 } ) ) ] );
		version( &[ ( 0 , "rolled" , json!( { "die": 1 } ) ) , ( 0 , "bought" , json!( { "space": at , "amount": 1 } ) ) ] );
		state.log[ 0 ].v - 1
	}

	#[test]
	fn a_lively_voice_tells_every_step_of_every_player() {
		let mut state = game();
		let from = played( &mut state );
		let at = stall( &state );
		let the = format!( "the {}" , space( &state , at ) );
		let lively = style( Change { encouragement: Some( Encouragement::None ) , ..Change::default() } );
		let steps = |style: &Style , n: u64| happened( &language() , &state , 0 , style , from + n - 1 , from + n ).into_iter().map( |said| said.text ).collect::<Vec<_>>();
		assert_eq!( steps( &lively , 1 ) , [ "You rolled a six!".to_string() , format!( "You land on {the}!" ) , "You get money!".into() ] );
		assert_eq!( steps( &lively , 2 ) , [ "Biscuit rolled a two!".to_string() , format!( "Biscuit lands on {the}!" ) , "Biscuit pays to see it!".into() ] );
		assert_eq!( steps( &lively , 3 )[ 2 ] , "Clover pays you!" );
		let full = style( Change { encouragement: Some( Encouragement::None ) , simple: Some( false ) , ..Change::default() } );
		assert_eq!( steps( &full , 3 )[ 2 ] , "Clover pays you 2!" );
		assert!( happened( &language() , &state , 0 , &lively , from + 4 , from + 4 ).is_empty() );
		let lines = happened( &language() , &state , 0 , &lively , from , from + 4 );
		assert!( lines.windows( 2 ).all( |two| two[ 0 ].line < two[ 1 ].line && two[ 0 ].version <= two[ 1 ].version ) , "one after the other" );
	}

	#[test]
	fn a_short_voice_tells_each_roll_and_what_came_of_it() {
		let mut state = game();
		let from = played( &mut state );
		let short = style( Change { narration: Some( Narration::Short ) , ..Change::default() } );
		let say = |style: &Style , since , until| joined( &happened( &language() , &state , 0 , style , from + since , from + until ) );
		assert_eq!( say( &short , 0 , 1 ) , "You rolled a six! You get money!" );
		assert_eq!( say( &short , 1 , 3 ) , "Biscuit rolled a two! Biscuit pays to see it! Clover rolled a five! Clover pays you!" );
		let lively = style( Change::default() );
		assert!( say( &lively , 0 , 4 ).starts_with( "You rolled a six! You get money! Biscuit" ) , "what is long ago is told in short" );
	}

	#[test]
	fn a_comment_comes_after_something_good_and_only_then() {
		let mut state = game();
		let from = played( &mut state );
		let all = |encouragement: Encouragement , n: u64| {
			let style = style( Change { encouragement: Some( encouragement ) , ..Change::default() } );
			joined( &happened( &language() , &state , 0 , &style , from + n - 1 , from + n ) )
		};
		assert!( all( Encouragement::Some , 4 ).len() > all( Encouragement::None , 4 ).len() );
		assert_eq!( all( Encouragement::ALot , 2 ) , all( Encouragement::None , 2 ) , "to pay for a show is nothing to be happy about" );
		let texts = language();
		for who in [ "mine" , "theirs" ] {
			for n in 1..=COMMENTS {
				let text = texts.get( &format!( "voice.tell.comment.{who}_{n}" ) ).to_lowercase();
				assert!( !text.contains( "yes" ) && !text.contains( '?' ) , "{text}" );
			}
		}
	}
}
