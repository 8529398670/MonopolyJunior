// Tells the game while the board shows it: each step of a move is said when
// the player can see it, and not before. The table (table.js, steady.js) calls
// seen() when a step's result shows, and done() before it goes on.
//
// With "board waits" the next step starts once the last one has been said, for
// a limited time. With "voice keeps up" the board goes on, and a step that is
// no longer the latest is left out.
const Narrate = {
	// The longest the board waits for one step's words.
	mostMs: 8000,
	// The texts of one move, by the number of the log's line.
	version: 0,
	texts: new Map(),
	// The line shown last, and the promise of its words.
	latest: 0,
	saying: null,

	// Whether this page tells the move the board is about to show.
	active() { return Voice.speaks && Voice.active() && Voice.heardAt === Table.game.id; },

	waits() { return Voice.settings.sync !== "voice_keeps_up"; },

	// Gets the words of a move before the board shows it.
	async load( version ) {
		this.texts = new Map();
		this.version = 0;
		if ( !this.active() ) return;
		const id = Table.game.id;
		try {
			const out = await Api.questions( id , version - 1 );
			if ( !Table.game || Table.game.id !== id ) return;
			( out.lines || [] ).filter( ( one ) => one.version === version ).forEach( ( one ) => this.texts.set( one.line , one.text ) );
			this.version = version;
		} catch ( error ) { /* told afterwards, all at once */ }
	},

	// The result of a step is on the screen now. Told once, however often it is called.
	seen( entry ) {
		const text = this.texts.get( entry.n );
		if ( !text ) return;
		this.texts.delete( entry.n );
		const run = Table.run;
		this.latest = entry.n;
		const gone = () => !Voice.speaks || !Voice.active() || run !== Table.run || ( !this.waits() && this.latest !== entry.n );
		this.saying = Voice.say( text , gone , null , true );
	},

	// Resolves when the board may go on.
	async done() {
		const saying = this.saying;
		this.saying = null;
		if ( saying && this.waits() ) await Promise.race( [ saying , Voice.wait( this.mostMs ) ] );
	},

	// The whole move has been told: Voice does not say it again.
	told( version ) {
		if ( this.version === version && this.active() ) Voice.heard = Math.max( Voice.heard || 0 , version );
	},
};
