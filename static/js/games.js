// The Games screen: the tables, a quick game against the computer, and the
// form that opens a table.
const Games = {
	me: null,
	rows: [],
	next: null,
	character: "snail",
	paces: [ 800 , 1500 , 2500 , 4000 , 6000 ],
	closings: [ 25 , 50 , 100 , 0 ],
	parks: [ "amusement" , "clover" ],
	rules: [ "standard" , "classic" ],
	characterKey: "park.character",

	async init( me ) {
		this.me = me;
		try {
			const saved = window.localStorage.getItem( this.characterKey );
			if ( saved in Art.characters ) this.character = saved;
		} catch ( error ) { /* the first one */ }
		this.fillPaces( Dom.get( "game-pace" ) );
		this.fillClosings( Dom.get( "game-closing" ) );
		this.fill( Dom.get( "game-park" ) , this.parks , ( park ) => this.parkName( park ) );
		this.fill( Dom.get( "game-rules" ) , this.rules , ( rules ) => this.rulesName( rules ) );
		Dom.get( "game-pace" ).value = "2500";
		Dom.get( "game-closing" ).value = "100";
		this.renderCharacters();
		Dom.onPress( Dom.get( "games-quick" ) , () => this.quick() );
		Dom.onSubmit( Dom.get( "game-form" ) , ( event ) => { event.preventDefault(); return this.create(); } );
		Dom.onPress( Dom.get( "games-more" ) , () => this.more() );
		Changes.watch( "games" , { screen: "games" , refresh: () => this.refresh() } );
		await this.refresh();
	},

	parkName( park ) { return I18n.get( "games.parks." + park ); },
	rulesName( rules ) { return I18n.get( "games.rules." + rules ); },
	paceName( ms ) { return I18n.get( "games.paces.p" + ms ); },
	closingName( rounds ) { return rounds === 0 ? I18n.get( "games.closing_never" ) : Words.fill( "games.closing_rounds" , { rounds: rounds } ); },
	fillPaces( select ) { this.fill( select , this.paces , ( ms ) => this.paceName( ms ) ); },
	fillClosings( select ) { this.fill( select , this.closings , ( rounds ) => this.closingName( rounds ) ); },
	fill( select , values , name ) {
		select.replaceChildren( ...values.map( ( value ) => Dom.el( "option" , { text: name( value ) , attrs: { value: String( value ) } } ) ) );
	},

	summary( game ) {
		return [ this.parkName( game.park ) , this.rulesName( game.rules ) , Words.fill( "games.up_to" , { count: game.max_players } ) , this.closingName( game.closing ) ].join( " · " );
	},

	renderCharacters() {
		Dom.get( "game-characters" ).replaceChildren( ...Play.characterButtons( this.character , [] , ( name ) => {
			this.character = name;
			try { window.localStorage.setItem( this.characterKey , name ); } catch ( error ) { /* this visit only */ }
			this.renderCharacters();
			Dom.get( "game-characters" ).querySelector( '[aria-pressed="true"]' ).focus();
		} ) );
	},

	defaultName() { return Words.fill( "games.default_name" , { name: this.me.display_name } ).slice( 0 , 60 ); },

	// Straight into a game with two computer players.
	async quick() {
		try {
			const game = ( await Api.createGame( { name: this.defaultName() , max_players: 3 , character: this.character } ) ).game;
			await Api.gameDo( game.id , "bots/add" , { level: "normal" } );
			await Api.gameDo( game.id , "bots/add" , { level: "normal" } );
			await Api.gameDo( game.id , "start" );
			Nav.go( "/games/" + game.id );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	async create() {
		const picked = document.querySelector( '[name="game-players"]:checked' );
		try {
			const game = ( await Api.createGame( {
				name: Dom.get( "game-name" ).value.trim() || this.defaultName(),
				max_players: Number( picked.value ),
				closing: Number( Dom.get( "game-closing" ).value ),
				park: Dom.get( "game-park" ).value,
				rules: Dom.get( "game-rules" ).value,
				pace_ms: Number( Dom.get( "game-pace" ).value ),
				character: this.character,
			} ) ).game;
			Dom.get( "game-name" ).value = "";
			Nav.go( "/games/" + game.id );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	async refresh() {
		const out = await Api.games();
		this.rows = out.games;
		this.next = out.next;
		this.render();
	},

	async more() {
		const out = await Api.games( this.next );
		this.rows = this.rows.concat( out.games.filter( ( game ) => !this.rows.some( ( had ) => had.id === game.id ) ) );
		this.next = out.next;
		this.render();
	},

	render() {
		const groups = [ "playing" , "lobby" , "finished" ];
		Dom.show( Dom.get( "games-empty" ) , this.rows.length === 0 );
		Dom.show( Dom.get( "games-more" ) , this.next != null );
		Dom.get( "games-list" ).replaceChildren( ...groups.map( ( status ) => {
			const rows = this.rows.filter( ( game ) => game.status === status );
			if ( rows.length === 0 ) return null;
			return Dom.el( "section" , { class: "card" , children: [ Dom.el( "div" , { class: "card-body" , children: [
				Dom.el( "h3" , { class: "card-title" , text: I18n.get( "games.group_" + status ) } ),
				Dom.el( "ul" , { class: "games-grid" , children: rows.map( ( game ) => this.row( game ) ) } ),
			] } ) ] } );
		} ).filter( Boolean ) );
	},

	row( game ) {
		const mine = game.seats.some( ( seat ) => seat.user_id === this.me.id );
		const open = game.status === "lobby" && !mine && game.seats.length < game.max_players;
		let label = "games.watch";
		if ( game.status === "finished" ) label = "games.look";
		else if ( mine ) label = "games.continue";
		else if ( open ) label = "games.open";
		const manage = game.host_id === this.me.id || App.isAdmin( this.me );
		return Dom.el( "li" , { class: "game-row" , children: [
			Dom.el( "div" , { class: "min-w-0 flex-grow-1" , children: [
				Dom.el( "div" , { class: "fw-semibold text-truncate" , text: game.name } ),
				Dom.el( "div" , { class: "game-faces" , children: game.seats.map( ( seat ) => {
					const face = Art.face( seat.character , "game-face" );
					face.removeAttribute( "aria-hidden" );
					face.setAttribute( "role" , "img" );
					face.setAttribute( "aria-label" , seat.name );
					return face;
				} ) } ),
				Dom.el( "div" , { class: "small text-body-secondary text-truncate" , text: game.seats.map( ( seat ) => seat.name ).join( ", " ) } ),
			] } ),
			Dom.el( "div" , { class: "d-flex align-items-center gap-2" , children: [
				Dom.el( "a" , { class: "btn " + ( mine || open ? "btn-primary" : "btn-outline-primary" ) , text: I18n.get( label ) , attrs: { href: "/games/" + game.id , "aria-label": I18n.get( label ) + ": " + game.name } } ),
				manage && game.status !== "playing" && Dom.el( "button" , { class: "btn btn-outline-danger" , attrs: { type: "button" , "data-write": "" , "aria-label": Words.fill( "games.delete_named" , { name: game.name } ) } , children: [ Dom.el( "i" , { class: "bi bi-trash" , attrs: { "aria-hidden": "true" } } ) ] , on: { click: () => this.remove( game ) } } ),
			].filter( Boolean ) } ),
		] } );
	},

	// Deleted tables can be put back for ten minutes: the toast's Undo does.
	async remove( game ) {
		try {
			await Undo.run( {
				label: Words.fill( "games.delete_named" , { name: game.name } ),
				screen: "games",
				toast: true,
				do: () => Api.gameDo( game.id , "delete" ),
				undo: () => Api.gameDo( game.id , "restore" ),
			} );
		} catch ( error ) {
			App.showError( error.message );
			return false;
		}
		await this.refresh();
		return true;
	},
};
