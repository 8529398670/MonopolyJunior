// Stepping back through a game, move by move. The board is the table's own,
// shown an older view; the live game goes on underneath, and Back to the game
// returns to it.
const Replay = {
	steps: [],
	at: 0,
	views: null,
	timer: null,
	asked: 0,

	init() {
		Dom.get( "replay-first" ).addEventListener( "click" , () => this.go( 0 ) );
		Dom.get( "replay-prev" ).addEventListener( "click" , () => this.go( this.at - 1 ) );
		Dom.get( "replay-next" ).addEventListener( "click" , () => this.go( this.at + 1 ) );
		Dom.get( "replay-last" ).addEventListener( "click" , () => this.go( this.steps.length - 1 ) );
		Dom.get( "replay-play" ).addEventListener( "click" , () => this.toggle() );
		Dom.get( "replay-exit" ).addEventListener( "click" , () => this.exit() );
		Dom.get( "replay-range" ).addEventListener( "input" , ( event ) => this.go( Number( event.target.value ) ) );
	},

	async enter() {
		const id = Table.game.id;
		try {
			this.steps = ( await Api.gameHistory( id ) ).steps;
		} catch ( error ) {
			App.showError( error.message );
			return;
		}
		if ( !Table.game || Table.game.id !== id || this.steps.length === 0 ) return;
		this.views = new Map();
		Table.replaying = true;
		Table.closeInfo();
		Dom.show( Dom.get( "replay-bar" ) , true );
		const range = Dom.get( "replay-range" );
		range.max = this.steps.length - 1;
		await this.go( 0 );
		Dom.get( "replay-play" ).focus();
	},

	async view( index ) {
		const version = this.steps[ index ].version;
		if ( !this.views.has( version ) ) this.views.set( version , ( await Api.gameVersion( Table.game.id , version ) ).view );
		return this.views.get( version );
	},

	// Shows one step. Playing walks to it; anything else goes straight there.
	async go( index , walk ) {
		if ( !walk ) this.pause();
		const to = Math.max( 0 , Math.min( this.steps.length - 1 , index ) );
		const asked = ++this.asked;
		let view;
		try {
			view = await this.view( to );
		} catch ( error ) {
			this.pause();
			App.showError( error.message );
			return;
		}
		if ( asked !== this.asked || !Table.replaying ) return;
		this.at = to;
		Dom.get( "replay-range" ).value = to;
		Dom.text( Dom.get( "replay-count" ) , Words.fill( "replay.count" , { at: to + 1 , of: this.steps.length } ) );
		if ( walk ) Table.play( view );
		else Table.snap( view );
	},

	toggle() {
		if ( this.playing ) {
			this.pause();
			return;
		}
		this.playing = true;
		this.label();
		if ( this.at >= this.steps.length - 1 ) this.go( 0 , true ).then( () => { Table.snap( this.views.get( this.steps[ 0 ].version ) ); } );
		else this.next();
	},

	// The next step, once the board has caught up with this one.
	next() {
		window.clearTimeout( this.timer );
		if ( !this.playing ) return;
		if ( this.at >= this.steps.length - 1 ) {
			this.pause();
			return;
		}
		this.timer = window.setTimeout( () => this.go( this.at + 1 , true ) , 500 );
	},

	pause() {
		this.playing = false;
		window.clearTimeout( this.timer );
		this.label();
	},

	label() {
		const button = Dom.get( "replay-play" );
		const text = I18n.get( this.playing ? "replay.pause" : "replay.play" );
		button.setAttribute( "aria-label" , text );
		button.title = text;
		button.firstElementChild.className = "bi " + ( this.playing ? "bi-pause-fill" : "bi-play-fill" );
	},

	close() {
		this.pause();
		this.asked += 1;
		Table.replaying = false;
		Dom.show( Dom.get( "replay-bar" ) , false );
	},

	exit() {
		this.close();
		if ( Table.live ) Table.snap( Table.live );
	},
};
