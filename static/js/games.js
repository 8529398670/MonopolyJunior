// The Games screen: the tables, a quick game against the computer, and the
// form that opens a table.
const Games = {
	me: null,
	rows: [],
	next: null,
	character: "snail",
	paces: [ 800 , 1500 , 2500 , 4000 , 6000 , 10000 , 15000 , 25000 ],
	closings: [ 25 , 50 , 100 , 0 ],
	parks: [],
	rules: [ "classic" , "standard" ],
	characterKey: "park.character",
	lastKey: "park.new-game",

	async init( me ) {
		this.me = me;
		try {
			const saved = window.localStorage.getItem( this.characterKey );
			if ( saved in Art.characters ) this.character = saved;
		} catch ( error ) { /* the first one */ }
		await Board.init();
		this.parks = Object.keys( Board.parks );
		this.fillPaces( Dom.get( "game-pace" ) );
		this.fillClosings( Dom.get( "game-closing" ) );
		this.fill( Dom.get( "game-park" ) , this.parks , ( park ) => this.parkName( park ) );
		this.fill( Dom.get( "game-rules" ) , this.rules , ( rules ) => this.rulesName( rules ) );
		Dom.get( "game-pace" ).value = "2500";
		Dom.get( "game-closing" ).value = "100";
		this.recall();
		this.renderCharacters();
		Dom.onPress( Dom.get( "games-quick" ) , () => this.quick() );
		Dom.onSubmit( Dom.get( "game-form" ) , ( event ) => { event.preventDefault(); return this.create(); } );
		Dom.onPress( Dom.get( "games-more" ) , () => this.more() );
		Changes.watch( "games" , { screen: "games" , refresh: () => this.refresh() } );
		await this.refresh();
	},

	parkName( park ) { return Board.parks[ park ].name; },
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

	// The settings of the last table opened in this browser. The board and the
	// rules are kept as "board" and "rule_set": what is under "park" and "rules" was
	// chosen when others were the usual.
	recall() {
		let last = null;
		try { last = JSON.parse( window.localStorage.getItem( this.lastKey ) ); } catch ( error ) { /* the usual ones */ }
		if ( !last ) return;
		const players = Dom.get( "game-players-" + last.max_players );
		if ( players ) players.checked = true;
		Dom.get( "game-ask-buy" ).checked = last.ask_buy === true;
		Dom.get( "game-practice" ).checked = last.practice === true;
		[ [ "game-park" , this.parks , last.board ] , [ "game-rules" , this.rules , last.rule_set ] , [ "game-closing" , this.closings , last.closing ] , [ "game-pace" , this.paces , last.pace_ms ] ].forEach( ( [ id , values , value ] ) => {
			if ( values.includes( value ) ) Dom.get( id ).value = String( value );
		} );
	},

	// Straight into a game with two computer players.
	async quick() {
		try {
			const game = ( await Api.createGame( { name: this.defaultName() , max_players: 3 , character: this.character , park: Dom.get( "game-park" ).value , ask_buy: Dom.get( "game-ask-buy" ).checked , practice: Dom.get( "game-practice" ).checked } ) ).game;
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
			const settings = {
				max_players: Number( picked.value ),
				closing: Number( Dom.get( "game-closing" ).value ),
				pace_ms: Number( Dom.get( "game-pace" ).value ),
				ask_buy: Dom.get( "game-ask-buy" ).checked,
				practice: Dom.get( "game-practice" ).checked,
			};
			const park = Dom.get( "game-park" ).value;
			const rules = Dom.get( "game-rules" ).value;
			const name = Dom.get( "game-name" ).value.trim() || this.defaultName();
			const game = ( await Api.createGame( Object.assign( { name: name , character: this.character , park: park , rules: rules } , settings ) ) ).game;
			try { window.localStorage.setItem( this.lastKey , JSON.stringify( Object.assign( { board: park , rule_set: rules } , settings ) ) ); } catch ( error ) { /* this visit only */ }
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

	// Computer players change a table every few seconds: a menu someone has open
	// is left alone, and the list catches up when it closes.
	render() {
		const list = Dom.get( "games-list" );
		if ( list.querySelector( ".dropdown-menu.show" ) ) {
			if ( !this.waiting ) list.addEventListener( "hidden.bs.dropdown" , () => window.setTimeout( () => { this.waiting = false; this.render(); } ) , { once: true } );
			this.waiting = true;
			return;
		}
		const focused = list.contains( document.activeElement ) ? document.activeElement.closest( ".game-row" ) : null;
		const toggle = focused && document.activeElement.classList.contains( "row-menu-toggle" );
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
		if ( !focused ) return;
		const row = Dom.all( "#games-list .game-row" ).find( ( each ) => each.dataset.key === focused.dataset.key );
		const back = row && row.querySelector( toggle ? ".row-menu-toggle" : "a" );
		if ( back ) back.focus( { preventScroll: true } );
	},

	row( game ) {
		const mine = game.seats.some( ( seat ) => seat.user_id === this.me.id );
		const open = game.status === "lobby" && !mine && game.seats.length < game.max_players;
		let label = "games.watch";
		if ( game.status === "finished" ) label = "games.look";
		else if ( mine ) label = "games.continue";
		else if ( open ) label = "games.open";
		return Dom.el( "li" , { class: "game-row" , attrs: { "data-key": game.id } , children: [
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
				this.canManage( game ) && this.menu( game , () => this.refresh() ),
			].filter( Boolean ) } ),
		] } );
	},

	// ---- managing a table, from the list and from the table itself ---------------

	canManage( game ) { return game.host_id === this.me.id || App.isAdmin( this.me ); },

	// What its host or an admin may do to a table, behind one button. done runs
	// after each change but a delete, which answers for itself.
	menu( game , done ) {
		const item = ( label , run , danger ) => Dom.el( "button" , { class: danger ? "btn-outline-danger" : "" , text: I18n.get( label ) , attrs: { type: "button" , "data-write": "" } , on: { click: run } } );
		const holder = Dom.rowMenu( game.name , [
			item( "play.rename" , () => this.rename( game , done ) ),
			game.status !== "lobby" && item( "play.restart" , () => this.restart( game , done ) ),
			game.status === "playing" && item( "play.end" , () => this.end( game , done ) , true ),
			item( "play.delete" , async () => {
				if ( await this.remove( game ) && Nav.current() === "play" ) Nav.go( "/games" );
			} , true ),
		].filter( Boolean ) );
		holder.setAttribute( "data-write" , "" );
		return holder;
	},

	async rename( game , done ) {
		const to = async ( name ) => { await Api.gameDo( game.id , "rename" , { name: name } ); await done(); };
		const before = game.name;
		await Dom.form( {
			title: I18n.get( "play.rename" ),
			fields: [ { name: "name" , label: I18n.get( "games.name_label" ) , value: before , required: true , maxLength: 60 } ],
			save: async ( values ) => {
				const name = values.name.trim();
				if ( name === before ) return;
				await to( name );
				Undo.record( { label: I18n.get( "undo.rename_game" ) , toast: true , undo: () => to( before ) , redo: () => to( name ) } );
			},
		} );
	},

	async act( game , what , done , body ) {
		let out = null;
		try {
			out = await Api.gameDo( game.id , what , body );
		} catch ( error ) {
			App.showError( error.message );
			return null;
		}
		await done();
		return out;
	},

	async restart( game , done ) {
		if ( !( await Dom.confirm( Words.fill( "play.restart_confirm" , { name: game.name } ) ) ) ) return;
		const out = await this.act( game , "restart" , done );
		if ( !out ) return;
		// Back to the board it had, whoever has moved since. A game somebody ended
		// by hand cannot be gone back to.
		const text = Words.fill( "play.restarted_toast" , { name: game.name } );
		if ( out.game.can_undo ) Dom.toast( text , "ok" , { text: I18n.get( "undo.button" ) , run: () => this.act( game , "back" , done , { version: out.view.version - 1 } ) } );
		else Dom.toast( text , "ok" );
	},

	async end( game , done ) {
		if ( await Dom.confirm( Words.fill( "play.end_confirm" , { name: game.name } ) ) ) await this.act( game , "end" , done );
	},

	// Deleted tables can be put back for ten minutes: the toast's Undo does.
	// Only a game still being played is asked about first.
	async remove( game ) {
		if ( game.status === "playing" && !( await Dom.confirm( Words.fill( "play.delete_confirm" , { name: game.name } ) ) ) ) return false;
		try {
			await Undo.run( {
				label: I18n.get( "undo.deleted_game" ),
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
