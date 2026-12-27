// Tells the server what this page shows of the table, so that an agent on a
// call does not talk about a move before the player can see it. Only a page
// that somebody can see counts: a hidden one says that it shows nothing.
const Shown = {
	page: Math.random().toString( 36 ).slice( 2 ),
	beatMs: 8000,
	// The table last told about, and what was said of it.
	id: null,
	last: "",
	sending: false,
	waiting: false,

	init() {
		document.addEventListener( "visibilitychange" , () => this.tell() );
		window.addEventListener( "nav" , () => this.tell() );
		// It holds for 20 seconds on the server.
		window.setInterval( () => { this.last = ""; this.tell(); } , this.beatMs );
	},

	now() {
		const shows = Table.game && Table.shown && Table.live && Table.live.you != null && !Table.replaying && !document.hidden && Nav.current() === "play";
		return shows ? { id: Table.game.id , version: Table.shown.version , moving: Table.running } : null;
	},

	// One message at a time, so that they arrive in order; the last one always goes.
	async tell() {
		if ( this.sending ) {
			this.waiting = true;
			return;
		}
		this.sending = true;
		do {
			this.waiting = false;
			const now = this.now();
			if ( this.id && ( !now || now.id !== this.id ) ) await this.send( this.id , { version: 0 , moving: false , on: false } );
			this.id = now ? now.id : null;
			const said = now ? [ now.id , now.version , now.moving ].join( "|" ) : "";
			if ( now && said !== this.last ) await this.send( now.id , { version: now.version , moving: now.moving , on: true } );
			this.last = said;
		} while ( this.waiting );
		this.sending = false;
	},

	async send( id , body ) {
		try { await Api.gameDo( id , "shown" , Object.assign( { page: this.page } , body ) ); } catch ( error ) { /* the next beat says it again */ }
	},
};
