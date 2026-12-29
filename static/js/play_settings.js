// A person's own settings for the table: how the board looks, what moves and
// whether there is sound. They come with /api/me ("play") and are saved to the
// account, so they follow the person to every device and change nobody else's.
const PlaySettings = {
	mine: null,
	// Whether a change is kept: someone who may only look changes it for this visit.
	keeps: false,
	// What there is to set, in the order it shows: a list to pick from, or a switch.
	options: {
		shape: [ "long" , "square" ],
		edges: [ "straight" , "rounded" ],
		band: [ "inner" , "top" ],
		upright_top: null,
		ground: [ "quiet" , "colorful" ],
		middle: [ "sketch" , "drawings" , "picture" , "empty" ],
		property_pictures: null,
		other_pictures: null,
		names: null,
		prices: null,
		coins: null,
		symbols: null,
		tints: null,
		hide_players: null,
		motion: [ "full" , "gentle" , "soft" , "none" ],
		sound: null,
	},

	// What stands under Motion and sound. The rest is the look of the board.
	moves: [ "motion" , "sound" ],

	init( me ) {
		this.mine = Object.assign( {} , me.play );
		this.keeps = !me.viewing && me.role !== "viewer";
		const rows = ( isMove ) => Object.entries( this.options ).filter( ( [ name ] ) => this.moves.includes( name ) === isMove ).map( ( [ name , values ] ) => this.row( name , values ) );
		Dom.get( "option-look" ).replaceChildren( ...rows( false ) );
		Dom.get( "option-moves" ).replaceChildren( ...rows( true ) );
		Dom.get( "play-sound" ).addEventListener( "click" , () => this.set( { sound: !this.mine.sound } ) );
		this.apply();
		this.adopt();
	},

	// The account's settings changed somewhere else.
	take( play ) {
		if ( !this.mine || !this.keeps ) return;
		const next = Object.assign( {} , play );
		if ( Object.keys( next ).every( ( name ) => next[ name ] === this.mine[ name ] ) ) return;
		this.mine = next;
		this.apply();
	},

	row( name , values ) {
		const id = "option-" + name;
		const text = I18n.get( "play.options." + name );
		if ( values ) {
			const select = Dom.el( "select" , { class: "form-select" , attrs: { id: id } } );
			Games.fill( select , values , ( value ) => I18n.get( "play." + name + "_values." + value ) );
			select.addEventListener( "change" , () => this.set( { [ name ]: select.value } ) );
			return Dom.el( "div" , { children: [ Dom.el( "label" , { class: "form-label" , text: text , attrs: { for: id } } ) , select ] } );
		}
		const input = Dom.el( "input" , { class: "form-check-input" , attrs: { id: id , type: "checkbox" , role: "switch" } } );
		input.addEventListener( "change" , () => this.set( { [ name ]: input.checked } ) );
		return Dom.el( "div" , { class: "form-check form-switch" , children: [ input , Dom.el( "label" , { class: "form-check-label" , text: text , attrs: { for: id } } ) ] } );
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
		Board.setLook( mine );
		Dom.get( "table-play" ).classList.toggle( "is-still" , mine.motion === "none" );
		Dom.get( "table-play" ).classList.toggle( "is-soft" , mine.motion === "soft" );
		Play.showPlayers();
		Table.fit();
		Object.entries( this.options ).forEach( ( [ name , values ] ) => { Dom.get( "option-" + name )[ values ? "value" : "checked" ] = mine[ name ]; } );
		// Everything is upright already with the color on top.
		Dom.show( Dom.get( "option-upright_top" ).parentElement , mine.band === "inner" );
		const button = Dom.get( "play-sound" );
		const text = I18n.get( mine.sound ? "play.sound_off" : "play.sound_on" );
		button.setAttribute( "aria-label" , text );
		button.title = text;
		button.firstElementChild.className = "bi " + ( mine.sound ? "bi-volume-up-fill" : "bi-volume-mute-fill" );
	},
};
