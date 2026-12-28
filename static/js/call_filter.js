// The filter of a live call, on the browser's audio thread. The microphone comes
// in; what may reach the voice model goes out, a little later. A sound that is
// like one from the last few seconds goes out as silence, so that repeated words
// do not interrupt the voice.
//
// Nothing is lost by that. Every burst of sound is also sent to the page as it
// was, unfiltered, because an answer may be inside the repeats.
//
// Sounds are compared by their shape and not by their words: each piece is laid
// over the sound before it, in any place and a little faster or slower (dynamic
// time warping). So it needs no speech recognizer, it works for sounds that are
// no words, and a repeat may be much quieter than the first one.
//
// scripts/check_call_filter.js runs this file in Node.
const HOP_SECONDS = 0.0125;
const BANDS = 18;
const SHAPES = 10;
// The clips for the hidden answers.
const CLIP_RATE = 16000;

// How unlike an earlier sound a piece may be and still count as a repeat of it
// (like), and for how many seconds a sound is remembered. Tried on words
// from six computer voices, with up to twice the speed between two of the same
// word, 10 catches about 2 repeats in 3 and takes 1 different word in 12 for a
// repeat. It has not been tried on a real person's repeats.
const MODES = {
	everything: { delay: 0 , like: 0 , memory: 0 },
	gentle: { delay: 0.6 , like: 10 , memory: 4 },
	calm: { delay: 0.6 , like: 11 , memory: 8 },
};

class RepeatFilter {
	// send( message ) hears what happens: see post().
	constructor( rate , send ) {
		this.rate = rate;
		this.send = send;
		this.hop = Math.round( rate * HOP_SECONDS );
		this.size = 1;
		while ( this.size < rate * 0.02 ) this.size *= 2;
		this.window = Float32Array.from( { length: this.size } , ( _ , at ) => 0.5 - 0.5 * Math.cos( 2 * Math.PI * at / this.size ) );
		this.real = new Float32Array( this.size );
		this.imaginary = new Float32Array( this.size );
		this.edges = this.bandEdges();
		// Everything heard in the last seconds, by sample number.
		this.kept = new Float32Array( Math.ceil( rate * 16 ) );
		this.at = 0;
		this.frame = 0;
		this.floor = null;
		// The piece of sound going on, and the shapes of the ones before it.
		this.piece = null;
		this.heard = [];
		this.quiet = 0;
		this.blocked = [];
		this.gain = 1;
		this.burst = null;
		this.setMode( "gentle" );
	}

	setMode( name ) {
		this.mode = MODES[ name ] || MODES.gentle;
		this.delay = Math.round( this.mode.delay * this.rate );
	}

	// A new question: a word said before it may be the answer to it. Not in the
	// middle of a run, which has nothing to do with the question.
	fresh() {
		if ( this.quiet * HOP_SECONDS >= 0.5 ) this.heard = [];
	}

	bandEdges() {
		const mel = ( hertz ) => 2595 * Math.log10( 1 + hertz / 700 );
		const hertz = ( value ) => 700 * ( Math.pow( 10 , value / 2595 ) - 1 );
		const low = mel( 120 );
		const high = mel( Math.min( 7000 , this.rate * 0.48 ) );
		return Array.from( { length: BANDS + 1 } , ( _ , at ) => Math.round( hertz( low + ( high - low ) * at / BANDS ) * this.size / this.rate ) );
	}

	// input and output are one block of samples each.
	process( input , output ) {
		const size = this.kept.length;
		for ( let at = 0; at < input.length; at += 1 ) {
			this.kept[ this.at % size ] = input[ at ];
			this.at += 1;
			if ( this.at % this.hop === 0 && this.at >= this.size ) this.look();
			const from = this.at - 1 - this.delay;
			const passes = from >= 0 && !this.isBlocked( from );
			// A few milliseconds to open or close, or it clicks.
			this.gain += Math.max( -0.005 , Math.min( 0.005 , ( passes ? 1 : 0 ) - this.gain ) );
			if ( output ) output[ at ] = from >= 0 ? this.kept[ from % size ] * this.gain : 0;
		}
	}

	isBlocked( sample ) {
		if ( this.delay === 0 ) return false;
		while ( this.blocked.length && this.blocked[ 0 ][ 1 ] <= sample ) this.blocked.shift();
		return this.blocked.length > 0 && sample >= this.blocked[ 0 ][ 0 ];
	}

	// Looks at the newest few milliseconds.
	look() {
		this.frame += 1;
		const start = this.at - this.size;
		let power = 0;
		for ( let at = 0; at < this.size; at += 1 ) {
			const sample = this.kept[ ( start + at ) % this.kept.length ];
			power += sample * sample;
			this.real[ at ] = sample * this.window[ at ];
			this.imaginary[ at ] = 0;
		}
		const level = 10 * Math.log10( power / this.size + 1e-10 );
		// The room's own noise: down at once, up slowly, and slower while there is sound.
		if ( this.floor == null ) this.floor = Math.min( level , -45 );
		this.floor = level < this.floor ? this.floor * 0.8 + level * 0.2 : Math.min( this.floor + ( this.piece ? 0.005 : 0.04 ) , level );
		const over = level - this.floor;
		const isSound = level > -62 && over > ( this.piece ? 6 : 9 );
		if ( isSound ) this.sound( start );
		else this.silence();
	}

	sound( start ) {
		this.quiet = 0;
		if ( !this.piece ) this.piece = { from: Math.max( 0 , start - Math.round( this.rate * 0.03 ) ) , shapes: [] };
		if ( !this.burst ) {
			this.burst = { from: Math.max( 0 , this.piece.from - Math.round( this.rate * 0.2 ) ) , pieces: 0 , repeats: 0 };
			this.send( { type: "sound" , on: true } );
		}
		this.piece.shapes.push( this.shape() );
		// A run with no gaps in it is cut into pieces, so each is judged in time.
		if ( this.piece.shapes.length * HOP_SECONDS >= 0.42 ) this.close( true );
		if ( this.at - this.burst.from > this.rate * 10 ) this.endBurst( false );
	}

	silence() {
		this.quiet += 1;
		const quiet = this.quiet * HOP_SECONDS;
		if ( this.piece && quiet >= 0.08 ) this.close( false );
		if ( this.burst && !this.piece && quiet >= 0.8 ) this.endBurst( true );
	}

	// The piece is over: is it like something from just before?
	close( isCut ) {
		const piece = this.piece;
		// A piece with quiet on both sides is a whole word.
		piece.whole = !isCut && !this.isRunning;
		this.isRunning = isCut;
		this.piece = null;
		const oldest = this.frame - this.mode.memory / HOP_SECONDS;
		this.heard = this.heard.filter( ( one ) => one.frame >= oldest );
		// Too short to have a shape: it goes the way of the piece it hangs on to.
		const isShort = piece.shapes.length < 6;
		piece.shapes = RepeatFilter.moving( piece.shapes );
		const near = this.last && piece.from - this.last.until < this.rate * 0.15;
		const distance = isShort ? null : this.nearest( piece );
		const isRepeat = this.mode.delay > 0 && ( isShort ? Boolean( near && this.last.isRepeat ) : distance <= this.mode.like );
		if ( isRepeat ) this.blocked.push( [ piece.from , this.at ] );
		this.last = { until: this.at , isRepeat: isRepeat };
		if ( !isShort ) {
			const frame = this.frame;
			this.heard.push( { frame: frame , shapes: piece.shapes , whole: piece.whole } );
			if ( this.burst ) {
				this.burst.pieces += 1;
				if ( isRepeat ) this.burst.repeats += 1;
			}
			this.send( { type: "piece" , repeat: isRepeat , distance: distance } );
		}
	}

	// A burst ends with a quiet moment, or is cut when it goes on and on.
	endBurst( isOver ) {
		const burst = this.burst;
		this.burst = isOver ? null : { from: this.at , pieces: 0 , repeats: 0 };
		if ( isOver ) this.send( { type: "sound" , on: false } );
		if ( burst.pieces === 0 ) return;
		this.send( {
			type: "clip" , over: isOver , pieces: burst.pieces , repeats: burst.repeats , rate: Math.min( CLIP_RATE , this.rate ),
			// How long ago it began and ended, in seconds.
			began: ( this.at - burst.from ) / this.rate , ended: isOver ? this.quiet * HOP_SECONDS : 0,
			samples: this.clip( burst.from , this.at ),
		} );
	}

	// Kept samples at the rate of the clips: each new one is the middle of the
	// old ones it stands for.
	clip( from , until ) {
		const step = Math.max( 1 , this.rate / CLIP_RATE );
		const first = Math.max( from , until - this.kept.length + 1 );
		const out = new Float32Array( Math.floor( ( until - first ) / step ) );
		for ( let at = 0; at < out.length; at += 1 ) {
			const begin = first + Math.floor( at * step );
			const end = Math.max( begin + 1 , first + Math.floor( ( at + 1 ) * step ) );
			let sum = 0;
			for ( let sample = begin; sample < end; sample += 1 ) sum += this.kept[ sample % this.kept.length ];
			out[ at ] = sum / ( end - begin );
		}
		return out;
	}

	// What the newest moment sounds like, whatever its volume.
	shape() {
		RepeatFilter.transform( this.real , this.imaginary );
		const bands = new Float32Array( BANDS );
		let loudest = -100;
		for ( let band = 0; band < BANDS; band += 1 ) {
			let sum = 0;
			const end = Math.max( this.edges[ band ] + 1 , this.edges[ band + 1 ] );
			for ( let bin = this.edges[ band ]; bin < end; bin += 1 ) sum += this.real[ bin ] * this.real[ bin ] + this.imaginary[ bin ] * this.imaginary[ bin ];
			bands[ band ] = 10 * Math.log10( sum / ( end - this.edges[ band ] ) + 1e-9 );
			loudest = Math.max( loudest , bands[ band ] );
		}
		// Far under the loudest band there is only the room.
		for ( let band = 0; band < BANDS; band += 1 ) bands[ band ] = Math.max( bands[ band ] , loudest - 50 );
		const out = new Float32Array( SHAPES );
		for ( let at = 0; at < SHAPES; at += 1 ) {
			for ( let band = 0; band < BANDS; band += 1 ) out[ at ] += bands[ band ] * Math.cos( Math.PI * ( at + 1 ) * ( band + 0.5 ) / BANDS );
			out[ at ] *= Math.sqrt( at + 1 ) / BANDS;
		}
		return out;
	}

	// Each shape together with how it is changing: "no" and "on" have the same
	// sounds in them.
	static moving( shapes ) {
		const last = shapes.length - 1;
		return shapes.map( ( shape , at ) => {
			const after = shapes[ Math.min( last , at + 3 ) ];
			const before = shapes[ Math.max( 0 , at - 3 ) ];
			const out = new Float32Array( SHAPES * 2 );
			for ( let index = 0; index < SHAPES; index += 1 ) {
				out[ index ] = shape[ index ];
				out[ SHAPES + index ] = after[ index ] - before[ index ];
			}
			return out;
		} );
	}

	// How far the piece is from the earlier sound most like it, where 0 is
	// the same. A whole word is laid over whole words. A piece
	// cut out of a run may begin anywhere, and so has to fit better.
	nearest( piece ) {
		const whole = this.heard.filter( ( one ) => one.whole ).map( ( one ) => one.shapes );
		const words = piece.whole ? whole.map( ( shapes ) => RepeatFilter.distance( piece.shapes , shapes , true ) ) : [];
		const before = this.heard.flatMap( ( one ) => piece.whole && one.whole ? [] : one.shapes );
		const anywhere = before.length >= piece.shapes.length / 2 ? RepeatFilter.distance( piece.shapes , before , false ) * 1.15 : Infinity;
		return Math.min( anywhere , ...words );
	}

	static distance( shapes , before , isWhole ) {
		const count = before.length;
		const slack = isWhole ? Math.ceil( Math.min( count , shapes.length ) * 0.15 ) : count;
		let costs = new Float32Array( count + 1 ).fill( Infinity ).fill( 0 , 0 , slack + 1 );
		let steps = new Float32Array( count + 1 );
		let nextCosts = new Float32Array( count + 1 );
		let nextSteps = new Float32Array( count + 1 );
		let least = Infinity;
		shapes.forEach( ( shape , row ) => {
			nextCosts[ 0 ] = isWhole && row < slack ? 0 : Infinity;
			nextSteps[ 0 ] = 0;
			for ( let at = 1; at <= count; at += 1 ) {
				const other = before[ at - 1 ];
				let sum = 0;
				for ( let index = 0; index < shape.length; index += 1 ) sum += ( shape[ index ] - other[ index ] ) * ( shape[ index ] - other[ index ] );
				const cost = Math.sqrt( sum );
				// Waiting on one spot, in either sound, costs a little extra.
				let best = costs[ at - 1 ] + cost;
				let from = steps[ at - 1 ];
				if ( costs[ at ] + cost + 1 < best ) { best = costs[ at ] + cost + 1; from = steps[ at ]; }
				if ( nextCosts[ at - 1 ] + cost + 1 < best ) { best = nextCosts[ at - 1 ] + cost + 1; from = nextSteps[ at - 1 ]; }
				nextCosts[ at ] = best;
				nextSteps[ at ] = from + 1;
			}
			const isLast = row === shapes.length - 1;
			if ( isWhole && row >= shapes.length - 1 - slack ) least = Math.min( least , nextCosts[ count ] / nextSteps[ count ] );
			if ( isLast ) for ( let at = Math.max( 1 , count - slack ); at <= count; at += 1 ) least = Math.min( least , nextCosts[ at ] / nextSteps[ at ] );
			[ costs , nextCosts ] = [ nextCosts , costs ];
			[ steps , nextSteps ] = [ nextSteps , steps ];
		} );
		return least;
	}

	// The fast Fourier transform, in place.
	static transform( real , imaginary ) {
		const size = real.length;
		for ( let at = 1 , to = 0; at < size; at += 1 ) {
			let bit = size >> 1;
			for ( ; to & bit; bit >>= 1 ) to ^= bit;
			to ^= bit;
			if ( at < to ) {
				[ real[ at ] , real[ to ] ] = [ real[ to ] , real[ at ] ];
				[ imaginary[ at ] , imaginary[ to ] ] = [ imaginary[ to ] , imaginary[ at ] ];
			}
		}
		for ( let span = 2; span <= size; span *= 2 ) {
			const angle = -2 * Math.PI / span;
			for ( let half = 0; half < span / 2; half += 1 ) {
				const cosine = Math.cos( angle * half );
				const sine = Math.sin( angle * half );
				for ( let at = half; at < size; at += span ) {
					const other = at + span / 2;
					const r = real[ other ] * cosine - imaginary[ other ] * sine;
					const i = real[ other ] * sine + imaginary[ other ] * cosine;
					real[ other ] = real[ at ] - r;
					imaginary[ other ] = imaginary[ at ] - i;
					real[ at ] += r;
					imaginary[ at ] += i;
				}
			}
		}
	}
}

if ( typeof registerProcessor === "function" ) {
	registerProcessor( "call-filter" , class extends AudioWorkletProcessor {
		constructor() {
			super();
			this.filter = new RepeatFilter( sampleRate , ( message ) => this.port.postMessage( message , message.samples ? [ message.samples.buffer ] : [] ) );
			this.port.onmessage = ( event ) => {
				if ( event.data.mode ) this.filter.setMode( event.data.mode );
				if ( event.data.fresh ) this.filter.fresh();
			};
		}

		process( inputs , outputs ) {
			const input = inputs[ 0 ][ 0 ];
			if ( input ) this.filter.process( input , outputs[ 0 ][ 0 ] );
			return true;
		}
	} );
}

if ( typeof module !== "undefined" ) module.exports = { RepeatFilter };
