// A person's own settings for the table: how the board looks, what moves and
// whether there is sound. They come with /api/me ("play") and are saved to the
// account, so they follow the person to every device and change nobody else's.
const PlaySettings = {
	mine: null,
	// Whether a change is kept: someone who may only look changes it for this visit.
	keeps: false,
	motions: [ "full" , "gentle" , "none" ],

	init( me ) {
		this.mine = Object.assign( {} , me.play );
		this.keeps = !me.viewing && me.role !== "viewer";
		Games.fill( Dom.get( "option-look" ) , Board.looks , ( name ) => I18n.get( "play.looks." + name ) );
		Games.fill( Dom.get( "option-motion" ) , this.motions , ( name ) => I18n.get( "play.motions." + name ) );
		[ "look" , "motion" ].forEach( ( name ) => Dom.get( "option-" + name ).addEventListener( "change" , ( event ) => this.set( { [ name ]: event.target.value } ) ) );
		[ "center" , "names" , "sound" ].forEach( ( name ) => Dom.get( "option-" + name ).addEventListener( "change" , ( event ) => this.set( { [ name ]: event.target.checked } ) ) );
		Dom.get( "play-sound" ).addEventListener( "click" , () => this.set( { sound: !this.mine.sound } ) );
		this.apply();
		this.adopt();
	},

	// Sound was a setting of each browser before: what was chosen there moves
	// to the account, once.
	adopt() {
		if ( !this.keeps ) return;
		try {
			const sound = window.localStorage.getItem( "park.sound" );
			window.localStorage.removeItem( "park.sound" );
			window.localStorage.removeItem( "park.look" );
			if ( sound === "off" ) this.set( { sound: false } );
		} catch ( error ) { /* nothing to move */ }
	},

	// Shows at once, and goes back if it could not be saved.
	async set( change ) {
		const was = Object.fromEntries( Object.keys( change ).map( ( name ) => [ name , this.mine[ name ] ] ) );
		Object.assign( this.mine , change );
		this.apply();
		if ( change.sound ) Sound.play( "coin" );
		if ( !this.keeps ) return;
		try {
			await Api.setPlaySettings( change );
		} catch ( error ) {
			Object.assign( this.mine , was );
			this.apply();
			App.showError( error.message );
		}
	},

	apply() {
		const mine = this.mine;
		Sound.on = mine.sound;
		Board.setLook( mine.look , mine.center );
		Dom.get( "table-play" ).classList.toggle( "is-still" , mine.motion === "none" );
		Table.fit();
		[ "look" , "motion" ].forEach( ( name ) => { Dom.get( "option-" + name ).value = mine[ name ]; } );
		[ "center" , "names" , "sound" ].forEach( ( name ) => { Dom.get( "option-" + name ).checked = mine[ name ]; } );
		const button = Dom.get( "play-sound" );
		const text = I18n.get( mine.sound ? "play.sound_off" : "play.sound_on" );
		button.setAttribute( "aria-label" , text );
		button.title = text;
		button.firstElementChild.className = "bi " + ( mine.sound ? "bi-volume-up-fill" : "bi-volume-mute-fill" );
	},
};
