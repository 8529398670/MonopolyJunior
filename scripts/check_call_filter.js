#!/usr/bin/env node
// Runs the filter of a live call (static/js/call_filter.js) on made-up words: a
// buzz through a few resonances, as a voice makes them. A run of repeats has to
// let one through, however quiet the later ones are, and a different word has to
// pass. It does not show how well the filter does on a real person's speech.
// Run by the tests, or on its own: node scripts/check_call_filter.js
const path = require( "path" );
const { RepeatFilter } = require( path.join( __dirname , ".." , "static" , "js" , "call_filter.js" ) );

let seed = 7;
const random = () => {
	seed = ( seed * 1103515245 + 12345 ) % 2147483648;
	return seed / 2147483648;
};

// Each sound of a word: its resonances in hertz, how much of it is a hiss, and
// how long it takes, in seconds.
const WORDS = {
	no: [ [ [ 280 , 1100 , 2300 ] , 0 , 0.07 ] , [ [ 520 , 950 , 2400 ] , 0 , 0.12 ] , [ [ 380 , 800 , 2300 ] , 0 , 0.12 ] ],
	yes: [ [ [ 290 , 2200 , 3000 ] , 0 , 0.07 ] , [ [ 560 , 1850 , 2550 ] , 0 , 0.12 ] , [ [ 4800 , 5800 , 6500 ] , 1 , 0.12 ] ],
	stop: [ [ [ 4600 , 5600 , 6400 ] , 1 , 0.1 ] , [ [ 730 , 1100 , 2450 ] , 0 , 0.16 ] , [ [ 500 , 900 , 2300 ] , 0 , 0.05 ] ],
	tram: [ [ [ 2500 , 3500 , 4300 ] , 1 , 0.05 ] , [ [ 660 , 1700 , 2400 ] , 0 , 0.17 ] , [ [ 260 , 1000 , 2100 ] , 0 , 0.12 ] ],
};

function word( rate , name , options ) {
	const { pitch = 210 , speed = 1 , volume = 0.25 } = options || {};
	const out = [];
	let phase = 0;
	const state = [ [ 0 , 0 ] , [ 0 , 0 ] , [ 0 , 0 ] ];
	const sounds = WORDS[ name ];
	sounds.forEach( ( [ resonances , hiss , seconds ] , at ) => {
		const count = Math.round( rate * seconds / speed );
		const next = ( sounds[ at + 1 ] || sounds[ at ] )[ 0 ];
		for ( let sample = 0; sample < count; sample += 1 ) {
			phase += pitch * ( 1 - 0.1 * sample / count ) / rate;
			let source = hiss ? ( random() - 0.5 ) * 0.7 : 0;
			if ( !hiss && phase >= 1 ) source = 1;
			phase %= 1;
			let sum = 0;
			resonances.forEach( ( middle , index ) => {
				const glide = sample / count > 0.6 ? ( sample / count - 0.6 ) * 1.2 : 0;
				const hertz = Math.min( middle + ( next[ index ] - middle ) * glide , rate * 0.47 );
				const width = Math.exp( -Math.PI * ( 80 + index * 40 ) / rate );
				const value = source * ( 1 - width ) * 6 + 2 * width * Math.cos( 2 * Math.PI * hertz / rate ) * state[ index ][ 0 ] - width * width * state[ index ][ 1 ];
				state[ index ] = [ value , state[ index ][ 0 ] ];
				sum += value / ( index + 1 );
			} );
			out.push( sum );
		}
	} );
	const loudest = out.reduce( ( most , sample ) => Math.max( most , Math.abs( sample ) ) , 1e-9 );
	return out.map( ( sample , at ) => sample / loudest * volume * Math.min( 1 , at / 200 , ( out.length - at ) / 400 ) );
}

// says is a list of [ word, options, seconds of quiet after it ].
function run( rate , mode , says ) {
	const samples = Array( Math.round( rate * 0.8 ) ).fill( 0 );
	const places = says.map( ( [ name , options , quiet ] ) => {
		const from = samples.length;
		for ( const sample of word( rate , name , options ) ) samples.push( sample );
		const until = samples.length;
		for ( let at = 0; at < rate * quiet; at += 1 ) samples.push( 0 );
		return [ from , until ];
	} );
	for ( let at = 0; at < rate * 2; at += 1 ) samples.push( 0 );
	const input = Float32Array.from( samples , ( sample ) => sample + ( random() - 0.5 ) * 0.002 );
	const messages = [];
	const filter = new RepeatFilter( rate , ( message ) => messages.push( message ) );
	filter.setMode( mode );
	const output = new Float32Array( input.length );
	const started = process.hrtime.bigint();
	let slowest = 0;
	for ( let at = 0; at + 128 <= input.length; at += 128 ) {
		const from = process.hrtime.bigint();
		filter.process( input.subarray( at , at + 128 ) , output.subarray( at , at + 128 ) );
		slowest = Math.max( slowest , Number( process.hrtime.bigint() - from ) / 1e6 );
	}
	const power = ( list , from , until ) => {
		let sum = 0;
		for ( let at = from; at < until; at += 1 ) sum += list[ at ] * list[ at ];
		return sum;
	};
	return {
		passed: places.map( ( [ from , until ] ) => power( output , from + filter.delay , until + filter.delay ) > power( input , from , until ) * 0.5 ),
		clips: messages.filter( ( message ) => message.type === "clip" ),
		distances: messages.filter( ( message ) => message.type === "piece" ).map( ( message ) => message.distance ),
		share: Number( process.hrtime.bigint() - started ) / 1e9 / ( input.length / rate ),
		slowest: slowest,
	};
}

const problems = [];
function expect( name , rate , mode , says , wanted ) {
	const got = run( rate , mode , says );
	const letters = ( list ) => list.map( ( passes ) => passes ? "+" : "-" ).join( "" );
	if ( process.argv.includes( "-v" ) ) console.log( rate , mode , name , letters( got.passed ) , got.distances.map( ( one ) => one.toFixed( 2 ) ).join( " " ) , "cpu" , got.share.toFixed( 3 ) , "slowest ms" , got.slowest.toFixed( 1 ) );
	if ( letters( got.passed ) !== wanted ) problems.push( `${name} at ${rate}: ${letters( got.passed )} and not ${wanted}` );
	return got;
}

for ( const rate of [ 48000 , 44100 , 24000 , 16000 ] ) {
	const softer = [ 0 , 1 , 2 , 3 , 4 ].map( ( at ) => [ "no" , { volume: 0.25 * Math.pow( 0.6 , at ) , speed: 1 + at * 0.08 , pitch: 210 + at * 8 } , 0.15 ] );
	const got = expect( "a run that gets quieter and faster" , rate , "gentle" , softer , "+----" );
	const clip = got.clips[ 0 ];
	if ( got.clips.length !== 1 || clip.repeats < 4 || clip.samples.length / clip.rate < 2 ) problems.push( `the whole run is not one clip at ${rate}` );
	expect( "a yes after a run of no" , rate , "gentle" , [ ...softer , [ "yes" , {} , 0.3 ] ] , "+----+" );
	expect( "stop inside a run" , rate , "gentle" , [ softer[ 0 ] , softer[ 1 ] , [ "stop" , {} , 0.15 ] , softer[ 2 ] ] , "+-+-" );
	expect( "different words" , rate , "gentle" , [ [ "tram" , {} , 0.2 ] , [ "yes" , {} , 0.2 ] , [ "no" , {} , 0.2 ] ] , "+++" );
	expect( "a phrase twice" , rate , "gentle" , [ [ "yes" , {} , 0.05 ] , [ "tram" , {} , 0.3 ] , [ "yes" , { pitch: 225 } , 0.05 ] , [ "tram" , { pitch: 225 } , 0.3 ] ] , "++--" );
	expect( "the same word after a long quiet" , rate , "gentle" , [ [ "no" , {} , 5 ] , [ "no" , {} , 0.2 ] ] , "++" );
	expect( "with the filter off" , rate , "everything" , softer , "+++++" );
}

if ( problems.length ) {
	console.error( problems.join( "\n" ) );
	process.exit( 1 );
}
console.log( "the filter lets one of each run through" );
