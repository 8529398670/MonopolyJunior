// Saying a sentence out loud with the voice the device already has: the
// browser's own speechSynthesis. Nothing is downloaded, and nothing is sent
// anywhere.
//
// Two facts about browsers shape this:
//   - The list of voices is often empty at first and fills in later.
//   - iPads speak only after a press on the page. unlock() uses the first one;
//     from then on the page may speak by itself.
const Speech = {
	language: "en-US",
	voices: [],
	unlocked: false,
	// Goes up with every sentence, so the end of a cut-off one is not taken for
	// the end of the next.
	turn: 0,
	finish: null,

	supported() { return "speechSynthesis" in window && "SpeechSynthesisUtterance" in window; },

	init( onUnlock ) {
		if ( !this.supported() ) return;
		const read = () => { this.voices = window.speechSynthesis.getVoices() || []; };
		read();
		window.speechSynthesis.addEventListener( "voiceschanged" , read );
		const unlock = () => {
			if ( this.unlocked ) return;
			this.unlocked = true;
			// Said inside the press itself, or Safari does not count it.
			const nothing = new SpeechSynthesisUtterance( " " );
			nothing.volume = 0;
			window.speechSynthesis.speak( nothing );
			onUnlock();
		};
		[ "click" , "keydown" ].forEach( ( name ) => document.addEventListener( name , unlock , { capture: true } ) );
	},

	voice() {
		const like = ( test ) => this.voices.find( ( voice ) => test( String( voice.lang || "" ).toLowerCase().replace( "_" , "-" ) ) );
		return like( ( lang ) => lang === this.language.toLowerCase() ) || like( ( lang ) => lang.startsWith( "en" ) ) || null;
	},

	// Says a text and resolves when it has been said, or cut off.
	say( text , rate ) {
		this.stop();
		const words = String( text || "" ).trim();
		if ( !this.supported() || !this.unlocked || words === "" ) return Promise.resolve();
		const turn = ++this.turn;
		return new Promise( ( resolve ) => {
			const said = new SpeechSynthesisUtterance( words );
			const voice = this.voice();
			if ( voice ) said.voice = voice;
			said.lang = voice ? voice.lang : this.language;
			said.rate = rate || 0.9;
			// Some engines never say that they are done: far past the time the
			// text can take, go on without them.
			const timer = window.setTimeout( () => this.stop() , 4000 + words.length * 160 / said.rate );
			this.finish = () => {
				window.clearTimeout( timer );
				this.finish = null;
				resolve();
			};
			const done = () => { if ( turn === this.turn && this.finish ) this.finish(); };
			said.addEventListener( "end" , done );
			said.addEventListener( "error" , done );
			window.speechSynthesis.speak( said );
		} );
	},

	stop() {
		this.turn += 1;
		// Only with something to cut off: cancel() on an idle engine can make
		// Safari drop the next sentence.
		if ( this.supported() && this.unlocked && ( window.speechSynthesis.speaking || window.speechSynthesis.pending ) ) window.speechSynthesis.cancel();
		if ( this.finish ) this.finish();
	},
};
