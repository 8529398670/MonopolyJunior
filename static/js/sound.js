// The table's few sounds, made here with the browser's own synthesizer, so
// there is no file to load. Off is remembered in this browser.
const Sound = {
	key: "park.sound",
	on: true,
	context: null,

	init() {
		try { this.on = window.localStorage.getItem( this.key ) !== "off"; } catch ( error ) { /* no storage: on */ }
	},

	set( on ) {
		this.on = on;
		try { window.localStorage.setItem( this.key , on ? "on" : "off" ); } catch ( error ) { /* kept for this visit only */ }
		if ( on ) this.play( "coin" );
	},

	// Each sound is its notes: frequency, when it starts and how long it lasts.
	notes: {
		roll: [ [ 190 , 0 , 0.05 ] , [ 230 , 0.09 , 0.05 ] , [ 170 , 0.19 , 0.05 ] , [ 250 , 0.3 , 0.06 ] ],
		hop: [ [ 420 , 0 , 0.06 ] ],
		coin: [ [ 880 , 0 , 0.07 ] , [ 1320 , 0.07 , 0.14 ] ],
		pay: [ [ 520 , 0 , 0.09 ] , [ 390 , 0.1 , 0.14 ] ],
		buy: [ [ 523 , 0 , 0.09 ] , [ 659 , 0.09 , 0.09 ] , [ 784 , 0.18 , 0.16 ] ],
		card: [ [ 700 , 0 , 0.05 ] , [ 940 , 0.06 , 0.12 ] ],
		splash: [ [ 240 , 0 , 0.12 ] , [ 150 , 0.1 , 0.2 ] ],
		turn: [ [ 660 , 0 , 0.1 ] , [ 880 , 0.12 , 0.16 ] ],
		win: [ [ 523 , 0 , 0.14 ] , [ 659 , 0.15 , 0.14 ] , [ 784 , 0.3 , 0.14 ] , [ 1047 , 0.45 , 0.4 ] ],
	},

	play( name ) {
		if ( !this.on || document.hidden || !window.AudioContext ) return;
		// A browser allows no sound before the first press on the page.
		if ( navigator.userActivation && !navigator.userActivation.hasBeenActive ) return;
		if ( !this.context ) this.context = new AudioContext();
		if ( this.context.state === "suspended" ) this.context.resume();
		const now = this.context.currentTime;
		this.notes[ name ].forEach( ( [ pitch , start , length ] ) => {
			const tone = this.context.createOscillator();
			const volume = this.context.createGain();
			tone.type = "triangle";
			tone.frequency.value = pitch;
			volume.gain.setValueAtTime( 0.0001 , now + start );
			volume.gain.exponentialRampToValueAtTime( 0.12 , now + start + 0.01 );
			volume.gain.exponentialRampToValueAtTime( 0.0001 , now + start + length );
			tone.connect( volume ).connect( this.context.destination );
			tone.start( now + start );
			tone.stop( now + start + length + 0.02 );
		} );
	},
};
