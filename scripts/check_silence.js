#!/usr/bin/env node
// Runs the asking of the game's page (static/js/voice.js and call.js) through
// long silences, on a clock of its own, so that many minutes take no time. The
// server, the board and the voice are stand-ins. It checks that each line of the
// script comes at its time, that the game plays on once and only after the last
// one, and that no noise in the room ends the asking or holds it up for long.
// Run it after a change to either file: node scripts/check_silence.js
const fs = require( "fs" );
const path = require( "path" );
const vm = require( "vm" );

const source = [ "voice.js" , "call.js" ].map( ( file ) => fs.readFileSync( path.join( __dirname , ".." , "static" , "js" , file ) , "utf8" ) ).join( "\n" );

const line = ( text , wait_ms ) => ( { text: text , prompts_yes: false , wait_ms: wait_ms } );
const script = ( repeats ) => ( {
	lines: [ line( "first" , 6000 ) , line( "second" , 15000 ) , line( "third" , 20000 ) , line( "fourth" , 25000 ) ],
	repeats: repeats , heard: "hear" , heard_prompts_yes: true , note_ms: 300000 , hold_ms: 15000 , backup: true,
} );

// Plays one silence of so many minutes. noise( world ) may make sound.
async function play( { minutes , repeats = 20 , move = "roll" , call = true , noise = () => {} , verdict = "unsure" , heard = "" , joins = false } ) {
	let now = 1000000;
	const start = now;
	const timers = [];
	const said = [];
	const sent = [];
	let clips = 0;
	const later = ( work , ms ) => { timers.push( { at: now + Math.max( 0 , ms || 0 ) , work: work } ); return timers.length; };
	const box = { textContent: "" };
	const element = new Proxy( function () {} , { get: ( target , name ) => name === "textContent" ? "" : name === "classList" ? { toggle() {} } : element , apply: () => element , set: () => true } );
	class Clock extends Date { static now() { return now; } }
	const pace = { speech_rate: 0.9 };
	const cards = [];
	const world = {
		Date: Clock , Math , Promise , JSON , Object , String , Number , Boolean , Array , Set , RegExp , console,
		window: { setTimeout: later , setInterval: () => 0 , clearTimeout() {} , addEventListener() {} , localStorage: { getItem: () => null , setItem() {} } },
		document: { hidden: false , addEventListener() {} } , navigator: {},
		Dom: { get: ( id ) => id === "voice-ask" ? box : element , show() {} , text( target , text ) { if ( target === box ) { box.textContent = text; if ( text ) cards.push( text ); } } , toast() {} } , I18n: { get: ( key ) => key } , Words: { fill: ( key ) => key },
		Shortcuts: { register() {} } , Changes: { watch() {} } , App: { showError( text ) { throw new Error( text ); } } , Nav: { current: () => "play" },
		Board: { flash() {} } , Play: { load: async () => {} } , VoiceSettings: { render() {} } , CallSettings: { render() {} },
		CallSound: { fresh() {} , supported: () => true , load() {} , mode() {} , level: () => 0 , close() {} , wav: () => null },
		Speech: { supported: () => true , unlocked: true , stop() {} , say: async ( text ) => { said.push( [ ( now - start ) / 1000 , text ] ); await new Promise( ( done ) => later( done , 2000 ) ); } },
		Table: { game: { id: "g" , rev: 1 , status: "playing" } , live: { you: 0 , version: 3 , players: [ { at: 1 } ] } , running: false , replaying: false , renderPrompt() {} },
		Api: {
			hearClip: async () => { clips += 1; return { verdict: verdict , heard: heard }; },
			gameDo: async ( id , what , body ) => {
				if ( what === "quiet" ) sent.push( [ ( now - start ) / 1000 , body.event , body.seconds ] );
				if ( what === "answer" ) sent.push( [ ( now - start ) / 1000 , what , body.answer || "" ] );
				return what === "speaking" ? { speaks: true , agent_here: false } : { praise: "" , said: "" };
			},
		},
	};
	world.globalThis = world;
	vm.createContext( world );
	vm.runInContext( source + "\nglobalThis.Voice = Voice; globalThis.Call = Call;" , world );
	const { Voice , Call } = world;
	Voice.settings = { on: true , talker: call ? "call" : "device" , sync: "board_waits" , ask_roll: true , pace: pace , style: { simple: false } , script: { backup: true } , notes: {} };
	Voice.aloud = true;
	Voice.heard = 3;
	Voice.heardAt = "g";
	Voice.update = async () => {};
	if ( call ) {
		Call.state = "on";
		Call.settings = { max_minutes: 60 , ready: {} };
		Call.startedAt = Call.busyAt = now;
		// The call's voice says a line in two seconds.
		Call.say = world.Speech.say;
	}
	// A call that joins has spoken before, some moves ago, and the board is still moving.
	let snapped = 0;
	if ( joins ) {
		world.Table.running = true;
		world.Table.snap = () => { snapped += 1; world.Table.running = false; };
		Voice.heard = 1;
		Voice.join();
	}
	Voice.begin( { state: "ask" , version: 3 , happened: joins ? "old news" : "" , ask_after_ms: 0 , pace: pace , tone: { simple: false } , questions: [ { move: move , ask: "first" , card: "card" , prompts_yes: false , reason: "" } ] , script: script( repeats ) } );
	const ticks = minutes * 600;
	for ( let tick = 0; tick < ticks; tick += 1 ) {
		noise( Call , ( now - start ) / 1000 );
		if ( call ) Call.tick();
		const until = now + 100;
		for ( ;; ) {
			for ( let turn = 0; turn < 12; turn += 1 ) await null;
			const next = timers.reduce( ( best , timer ) => timer.at <= until && ( !best || timer.at < best.at ) ? timer : best , null );
			if ( !next ) break;
			timers.splice( timers.indexOf( next ) , 1 );
			now = Math.max( now , next.at );
			next.work();
		}
		now = until;
	}
	return { said: said , sent: sent , clips: clips , live: Call.state === "on" , cards: cards , snapped: snapped };
}

let failed = 0;
function check( name , ok , shown ) {
	if ( !ok ) failed += 1;
	console.log( ( ok ? "ok      " : "FAILED  " ) + name + ( ok ? "" : "  " + JSON.stringify( shown ) ) );
}

// The longest time between two asks, up to the end.
const longest = ( said , end ) => said.map( ( [ at ] ) => at ).concat( end ).reduce( ( [ most , last ] , at ) => [ Math.max( most , at - last ) , at ] , [ 0 , 0 ] )[ 0 ];

( async () => {
	const quiet = await play( { minutes: 12 } );
	const at = quiet.said.map( ( [ second , text ] ) => [ Math.round( second ) , text ] );
	check( "the lines come in order, each after the wait of the one before, and then again" , JSON.stringify( at.slice( 0 , 5 ) ) === JSON.stringify( [ [ 0 , "first" ] , [ 8 , "second" ] , [ 25 , "third" ] , [ 47 , "fourth" ] , [ 74 , "first" ] ] ) , at.slice( 0 , 5 ) );
	check( "12 minutes of quiet: it goes on asking" , longest( quiet.said , 720 ) <= 28 && quiet.live , at );
	check( "the helper is told once about a long silence" , quiet.sent.filter( ( [ , event ] ) => event === "long" ).length === 1 , quiet.sent );

	check( "the card stays as it is" , quiet.cards.length > 0 && quiet.cards.every( ( text ) => text === "card" ) , quiet.cards );

	const noise = ( Call , second ) => {
		if ( second === 3 ) Call.hears( { type: "sound" , on: true } );
	};
	const loud = await play( { minutes: 12 , noise: noise } );
	check( "12 minutes of noise without end: it goes on asking" , longest( loud.said , 720 ) <= 47 && loud.live , loud.said );
	check( "the noise is on the list" , loud.sent.some( ( [ , event , seconds ] ) => event === "held" && seconds === 15 ) , loud.sent );

	// Sound for two seconds out of three, each listened to and taken for what may
	// have been an answer.
	const babble = ( Call , second ) => {
		const part = Math.round( second * 10 ) % 30;
		if ( part === 0 ) Call.hears( { type: "sound" , on: true } );
		if ( part !== 20 ) return;
		Call.hears( { type: "clip" , over: true , repeats: 0 , samples: [] , rate: 16000 } );
		Call.hears( { type: "sound" , on: false } );
	};
	const talking = await play( { minutes: 12 , noise: babble } );
	check( "12 minutes of sounds that may be answers: it goes on asking" , talking.clips > 200 && longest( talking.said , 720 ) <= 65 && talking.live , talking );

	const hears = ( result ) => result.said.filter( ( [ , text ] ) => text === "hear" );
	check( "what may have been an answer gets no I hear you" , hears( talking ).length === 0 , talking.said );

	// Repeated words for two seconds, once a minute.
	const repeats = ( Call , second ) => {
		const part = Math.round( second * 10 ) % 600;
		if ( part === 30 ) Call.hears( { type: "sound" , on: true } );
		if ( part !== 50 ) return;
		Call.hears( { type: "clip" , over: true , repeats: 3 , samples: [] , rate: 16000 } );
		Call.hears( { type: "sound" , on: false } );
	};
	const repeated = await play( { minutes: 4 , noise: repeats , verdict: "not_an_answer" , heard: "tram tram tram" } );
	check( "repeated words get an I hear you, once it is quiet" , hears( repeated ).length >= 2 && hears( repeated )[ 0 ][ 0 ] >= 9 && hears( repeated )[ 0 ][ 0 ] < 12 , repeated.said );
	check( "each time they are over" , hears( repeated ).length === 4 , repeated.said );
	const lines = repeated.said.map( ( [ , text ] ) => text ).filter( ( text ) => text !== "hear" );
	check( "and use up no line" , lines.every( ( text , n ) => text === [ "first" , "second" , "third" , "fourth" ][ n % 4 ] ) , lines );
	const often = await play( { minutes: 4 , noise: babble , verdict: "not_an_answer" , heard: "tram tram tram" } );
	check( "but not while they go on" , hears( often ).length === 0 && longest( often.said , 240 ) <= 80 , often.said );
	const room = await play( { minutes: 4 , noise: repeats , verdict: "not_an_answer" , heard: "" } );
	check( "a noise in the room gets none" , hears( room ).length === 0 , room.said );
	const answered = await play( { minutes: 1 , noise: repeats , verdict: "yes" , heard: "tram tram yes" } );
	check( "an answer in them counts at once" , hears( answered ).length === 0 && answered.sent.some( ( [ , what , answer ] ) => what === "answer" && answer === "yes" ) , answered );

	const joined = await play( { minutes: 1 , joins: true } );
	check( "a call that begins jumps to the open question" , joined.said[ 0 ][ 1 ] === "first" && joined.snapped === 1 && !joined.said.some( ( [ , text ] ) => text === "old news" ) , joined );

	const device = await play( { minutes: 12 , call: false } );
	check( "the device's own voice does the same" , longest( device.said , 720 ) <= 28 , device.said );

	// Four lines take 74 seconds with their words and waits.
	const defaults = ( result ) => result.sent.filter( ( [ , what , answer ] ) => what === "answer" && answer === "default" );
	for ( const [ repeats , said , second ] of [ [ 0 , 4 , 74 ] , [ 2 , 12 , 222 ] ] ) {
		const over = await play( { minutes: 8 , repeats: repeats } );
		check( "with " + repeats + " repeats it plays on once, after the last line" , over.said.length === said && defaults( over ).length === 1 && Math.round( defaults( over )[ 0 ][ 0 ] ) === second , over );
	}
	const held = await play( { minutes: 8 , repeats: 0 , noise: noise } );
	check( "a noise without end only makes that later" , held.said.length === 4 && defaults( held ).length === 1 && defaults( held )[ 0 ][ 0 ] <= 74 + 4 * 18 , held );
	process.exit( failed ? 1 : 0 );
} )();
