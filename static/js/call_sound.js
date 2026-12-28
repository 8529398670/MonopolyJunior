// The microphone of a live call: it opens it, runs the filter over it
// (js/call_filter.js) and tells what it hears. The sound check on the Yes or no
// play screen uses the same.
const CallSound = {
	key: "park.call",
	// What this browser listens with: open speakers or headphones, and which microphone.
	speaker: false,
	microphone: "",
	context: null,
	stream: null,
	node: null,
	meter: null,
	out: null,

	load() {
		try {
			const kept = JSON.parse( window.localStorage.getItem( this.key ) || "{}" );
			this.speaker = kept.speaker === true;
			this.microphone = typeof kept.microphone === "string" ? kept.microphone : "";
		} catch ( error ) { /* no storage: headphones and the usual microphone */ }
	},

	keep( change ) {
		Object.assign( this , change );
		try { window.localStorage.setItem( this.key , JSON.stringify( { speaker: this.speaker , microphone: this.microphone } ) ); } catch ( error ) { /* this visit only */ }
	},

	supported() { return Boolean( window.isSecureContext && navigator.mediaDevices && navigator.mediaDevices.getUserMedia && window.AudioWorkletNode && window.RTCPeerConnection ); },

	// Call it from a press: iPads start no sound otherwise. hears( message ) gets
	// the filter's messages, ended() is for a microphone that goes away.
	async open( mode , hears , ended ) {
		this.close();
		const context = new AudioContext();
		this.context = context;
		context.resume();
		// Very quiet repeats have to stay quiet, so nothing is made louder, and
		// noise suppression would take some of them for noise.
		const wanted = { echoCancellation: this.speaker , noiseSuppression: false , autoGainControl: false , channelCount: 1 };
		if ( this.microphone ) wanted.deviceId = { ideal: this.microphone };
		const stream = await navigator.mediaDevices.getUserMedia( { audio: wanted } );
		// Closed again while the browser was asking.
		if ( this.context !== context ) {
			stream.getTracks().forEach( ( track ) => track.stop() );
			throw new Error( "closed" );
		}
		this.stream = stream;
		await context.audioWorklet.addModule( "/js/call_filter.js" );
		if ( this.context !== context ) throw new Error( "closed" );
		this.node = new AudioWorkletNode( context , "call-filter" , { numberOfInputs: 1 , numberOfOutputs: 1 , outputChannelCount: [ 1 ] } );
		this.node.port.onmessage = ( event ) => { if ( this.context === context ) hears( event.data ); };
		this.mode( mode );
		this.meter = context.createAnalyser();
		this.out = context.createMediaStreamDestination();
		const source = context.createMediaStreamSource( stream );
		source.connect( this.meter );
		source.connect( this.node );
		this.node.connect( this.out );
		stream.getAudioTracks()[ 0 ].addEventListener( "ended" , () => { if ( this.context === context ) ended(); } );
	},

	mode( name ) { if ( this.node ) this.node.port.postMessage( { mode: name } ); },
	fresh() { if ( this.node ) this.node.port.postMessage( { fresh: true } ); },

	// The microphone in use, in the browser's words.
	name() { return this.stream ? this.stream.getAudioTracks()[ 0 ].label : ""; },

	// How loud it is now, from 0 to 1.
	level( meter ) {
		if ( !meter ) return 0;
		const samples = new Float32Array( meter.fftSize );
		meter.getFloatTimeDomainData( samples );
		return Math.sqrt( samples.reduce( ( sum , sample ) => sum + sample * sample , 0 ) / samples.length );
	},

	close() {
		if ( this.stream ) this.stream.getTracks().forEach( ( track ) => track.stop() );
		if ( this.context ) this.context.close().catch( () => { /* closed already */ } );
		this.context = this.stream = this.node = this.meter = this.out = null;
	},

	// A clip as a WAV file: mono, 16 bits, 16000 samples a second.
	wav( samples , rate ) {
		const count = Math.floor( samples.length * 16000 / rate );
		const view = new DataView( new ArrayBuffer( 44 + count * 2 ) );
		const text = ( at , words ) => [ ...words ].forEach( ( letter , index ) => view.setUint8( at + index , letter.charCodeAt( 0 ) ) );
		text( 0 , "RIFF" );
		view.setUint32( 4 , 36 + count * 2 , true );
		text( 8 , "WAVEfmt " );
		view.setUint32( 16 , 16 , true );
		view.setUint16( 20 , 1 , true );
		view.setUint16( 22 , 1 , true );
		view.setUint32( 24 , 16000 , true );
		view.setUint32( 28 , 32000 , true );
		view.setUint16( 32 , 2 , true );
		view.setUint16( 34 , 16 , true );
		text( 36 , "data" );
		view.setUint32( 40 , count * 2 , true );
		for ( let at = 0; at < count; at += 1 ) {
			const sample = samples[ Math.min( samples.length - 1 , Math.floor( at * rate / 16000 ) ) ];
			view.setInt16( 44 + at * 2 , Math.max( -1 , Math.min( 1 , sample ) ) * 32767 , true );
		}
		return view.buffer;
	},
};
