// One table, at /games/<id>: it loads the game, keeps it current, and owns the
// lobby and the side panel. The board is table.js.
//
// A change anywhere sends the topic "games", which cannot say which table, so
// this page asks with the rev it has and gets one small "no" when it is not
// behind.
const Play = {
	me: null,
	game: null,
	// The table last open in this visit, for the Voice and answers screen.
	lastId: null,
	sideKey: "park.side",

	init( me ) {
		this.me = me;
		const root = document.documentElement;
		try { root.classList.toggle( "play-side-hidden" , window.localStorage.getItem( this.sideKey ) === "hidden" ); } catch ( error ) { /* the panel shows */ }
		Dom.get( "play-panel-toggle" ).addEventListener( "click" , () => this.toggleSide() );
		this.initLobby();
		this.initOptions();
		Dom.onPress( Dom.get( "play-undo" ) , () => this.act( "undo" ) );
		Dom.onPress( Dom.get( "play-redo" ) , () => this.act( "redo" ) );
		Dom.onPress( Dom.get( "table-resume" ) , () => this.act( "resume" ) );
		[ "players" , "chat" , "log" , "options" ].forEach( ( pane ) => Dom.get( "play-tab-" + pane ).addEventListener( "shown.bs.tab" , () => this.paneOpened() ) );
		Dom.get( "play-side" ).addEventListener( "shown.bs.offcanvas" , () => this.paneOpened() );
		Table.onSettled = () => {
			this.renderSide();
			if ( Table.replaying && Replay.playing ) Replay.next();
		};
		Changes.watch( "games" , { screen: "play" , refresh: () => this.load() } );
		window.addEventListener( "people-changed" , () => {
			if ( !this.game ) return;
			if ( this.game.status === "lobby" ) this.renderLobby();
			this.renderPlayers();
		} );
		window.addEventListener( "nav" , () => this.onNav() );
		// A device that slept, or was in another app, may have lost its stream
		// without the browser saying so.
		document.addEventListener( "visibilitychange" , () => {
			if ( !document.hidden && this.game && Nav.current() === "play" ) this.load();
		} );
	},

	onNav() {
		const on = Nav.current() === "play";
		document.documentElement.classList.toggle( "play-mode" , on );
		Dom.show( Dom.get( "play-bar" ) , on );
		Dom.show( Dom.get( "play-panel-toggle" ) , on );
		if ( !on || ( this.game && this.game.id !== this.id() ) ) this.close();
		if ( on ) this.load();
	},

	close() {
		if ( !this.game ) return;
		this.closeSide();
		Replay.close();
		Table.close();
		Chat.close();
		this.game = null;
		this.managed = "";
		Dom.get( "play-manage" ).replaceChildren();
		this.showPlayers();
		Dom.show( Dom.get( "table-lobby" ) , false );
		Dom.show( Dom.get( "table-play" ) , false );
	},

	// The bar has room for the table's name or for its players, not both. The
	// players are there once the game has started, unless this person hides them.
	showPlayers() {
		const on = !!this.game && this.game.status !== "lobby" && !PlaySettings.mine.hide_players;
		Dom.show( Dom.get( "table-players" ) , on );
		Dom.get( "play-name" ).classList.toggle( "visually-hidden" , on );
	},

	id() { return decodeURIComponent( window.location.pathname.replace( /\/+$/ , "" ).split( "/" ).pop() ); },

	async load() {
		const id = this.id();
		const here = () => Nav.current() === "play" && this.id() === id;
		try {
			await Board.init();
			const rev = this.game && this.game.id === id ? this.game.rev : undefined;
			const out = await Api.game( id , rev );
			if ( here() && out.changed ) this.take( out );
		} catch ( error ) {
			if ( !here() ) return;
			if ( error.status === 404 ) {
				this.close();
				Nav.go( "/games" );
				App.showError( I18n.get( "play.not_found" ) );
				return;
			}
			App.showError( error.message );
		}
	},

	// A table from the server, whoever asked for it. An older one than this
	// page has, from a slow answer, is left alone.
	take( out ) {
		const game = out.game;
		if ( Nav.current() !== "play" || game.id !== this.id() ) return;
		if ( this.game && this.game.id === game.id && game.rev < this.game.rev ) return;
		this.newRequests( game );
		this.game = game;
		this.lastId = game.id;
		Board.use( game.park );
		Dom.get( "felt" ).setAttribute( "data-scenery" , Board.layout.scenery );
		const lobby = game.status === "lobby";
		Dom.show( Dom.get( "table-lobby" ) , lobby );
		Dom.show( Dom.get( "table-play" ) , !lobby );
		this.showPlayers();
		if ( lobby ) this.renderLobby();
		else Table.show( game , out.view );
		const title = I18n.get( "nav.page_title" );
		if ( title !== "" ) document.title = title.replace( "{screen}" , () => game.name ).replace( "{app}" , I18n.get( "app.title" ) );
		Dom.text( Dom.get( "play-name" ) , game.name );
		Chat.open( game.id );
		this.renderSide();
		Voice.update();
	},

	// Runs a change to this table and shows what came of it.
	async act( what , body ) {
		try {
			this.take( await Api.gameDo( this.game.id , what , body ) );
			return true;
		} catch ( error ) {
			App.showError( error.message );
			await this.load();
			return false;
		}
	},

	canManage() { return Boolean( this.game ) && Games.canManage( this.game ); },

	// Tells whoever can answer that somebody new asked for a seat.
	newRequests( game ) {
		if ( !Games.canManage( game ) ) return;
		const had = this.game && this.game.id === game.id ? this.game.requests : [];
		game.requests.filter( ( request ) => !had.some( ( each ) => each.user_id === request.user_id && each.seat === request.seat ) ).forEach( ( request ) => {
			Dom.toast( Words.fill( "play.request_toast" , { name: request.name , seat: game.seats[ request.seat ].name } ) , "ok" , { text: I18n.get( "play.request_accept" ) , run: () => this.answer( request , true ) } );
		} );
	},

	answer( request , accept ) { return this.act( "seat-request/answer" , { user_id: request.user_id , accept: accept } ); },

	// Its host's menu in the top bar, made again only when what it offers changes,
	// so an open one stays open while the game goes on.
	renderManage() {
		const game = this.game;
		const key = this.canManage() ? [ game.id , game.status , game.name ].join( "|" ) : "";
		if ( key === this.managed ) return;
		this.managed = key;
		Dom.get( "play-manage" ).replaceChildren( ...( key ? [ Games.menu( game , () => this.load() ) ] : [] ) );
		const toggle = Dom.get( "play-manage" ).querySelector( ".row-menu-toggle" );
		if ( toggle ) toggle.className = "btn app-icon-button row-menu-toggle";
	},

	mySeat() { return this.game ? this.game.seats.find( ( seat ) => seat.user_id === this.me.id ) || null : null; },

	// ---- the lobby -------------------------------------------------------------

	initLobby() {
		Dom.onPress( Dom.get( "lobby-join" ) , () => this.act( "join" , {} ) );
		Dom.onPress( Dom.get( "lobby-start" ) , () => this.act( "start" ) );
		Dom.onPress( Dom.get( "lobby-add-bot" ) , () => this.act( "bots/add" , { level: Dom.get( "lobby-level" ).value } ) );
		Dom.onPress( Dom.get( "lobby-leave" ) , () => this.leave() );
		Dom.get( "lobby-copy" ).addEventListener( "click" , () => Dom.copy( Dom.get( "lobby-link" ) ) );
		Qr.toggle( Dom.get( "lobby-qr-button" ) , Dom.get( "lobby-qr" ) , Dom.get( "lobby-link" ) );
	},

	renderLobby() {
		const game = this.game;
		const mine = this.mySeat();
		const host = game.host_id === this.me.id;
		const full = game.seats.length >= game.max_players;
		Dom.text( Dom.get( "lobby-heading" ) , game.name );
		Dom.text( Dom.get( "lobby-settings" ) , Games.summary( game ) );
		const seats = game.seats.map( ( seat ) => Dom.el( "li" , { class: "lobby-seat" , children: [
			Art.face( seat.character , "player-face" ),
			Dom.el( "span" , { class: "lobby-seat-name" , children: [
				Dom.el( "span" , { class: "fw-semibold d-flex align-items-center gap-1 min-w-0" , children: [ !seat.bot && Avatar.of( seat.user_id , seat.name , "xs" ) , Dom.el( "span" , { class: "text-truncate" , text: seat.name } ) ].filter( Boolean ) } ),
				Dom.el( "span" , { class: "small text-body-secondary" , text: seat.bot ? Words.fill( "games.bot_level" , { level: I18n.get( "games.levels." + seat.level ) } ) : I18n.get( "characters." + seat.character ) } ),
			] } ),
			seat.user_id === game.host_id && Dom.badge( I18n.get( "games.host_badge" ) , "secondary" ),
			host && seat.user_id !== game.host_id && Dom.el( "button" , { class: "btn-close ms-auto" , attrs: { type: "button" , "data-write": "" , "aria-label": Words.fill( "lobby.remove" , { name: seat.name } ) } , on: { click: () => this.unseat( seat ) } } ),
		].filter( Boolean ) } ) );
		for ( let empty = game.seats.length; empty < game.max_players; empty += 1 ) {
			seats.push( Dom.el( "li" , { class: "lobby-seat is-empty" , text: I18n.get( "lobby.empty_seat" ) } ) );
		}
		Dom.get( "lobby-seats" ).replaceChildren( ...seats );
		Dom.show( Dom.get( "lobby-pick" ) , Boolean( mine ) );
		if ( mine ) Dom.get( "lobby-characters" ).replaceChildren( ...this.characterButtons( mine.character , game.seats.filter( ( seat ) => seat !== mine ).map( ( seat ) => seat.character ) , ( name ) => this.act( "character" , { character: name } ) ) );
		Dom.show( Dom.get( "lobby-bots" ) , host && !full );
		Dom.show( Dom.get( "lobby-join" ) , !mine && !full );
		Dom.show( Dom.get( "lobby-start" ) , host );
		Dom.get( "lobby-start" ).disabled = game.seats.length < 2;
		Dom.show( Dom.get( "lobby-leave" ) , Boolean( mine ) );
		let hint = "";
		if ( host && game.seats.length < 2 ) hint = "lobby.need_two";
		else if ( mine && !host ) hint = "lobby.wait_host";
		else if ( !mine && full ) hint = "lobby.full";
		Dom.text( Dom.get( "lobby-hint" ) , hint ? I18n.get( hint ) : "" );
		Dom.show( Dom.get( "lobby-hint" ) , hint !== "" );
		Dom.text( Dom.get( "lobby-link" ) , window.location.origin + "/games/" + game.id );
	},

	// Six buttons, one a character; the ones taken cannot be pressed.
	characterButtons( chosen , taken , pick ) {
		return Object.keys( Art.characters ).map( ( name ) => {
			const label = I18n.get( "characters." + name );
			const button = Dom.el( "button" , { class: "character" , attrs: { type: "button" , "aria-pressed": String( name === chosen ) , "data-write": "" } , children: [ Art.face( name ) , Dom.el( "span" , { text: label } ) ] , on: { click: () => pick( name ) } } );
			button.disabled = taken.includes( name );
			return button;
		} );
	},

	async unseat( seat ) {
		if ( !seat.bot && !( await Dom.confirm( Words.fill( "lobby.remove_confirm" , { name: seat.name } ) ) ) ) return;
		await this.act( seat.bot ? "bots/remove" : "players/remove" , { user_id: seat.user_id } );
	},

	async leave() {
		const name = this.game.name;
		if ( this.game.seats.filter( ( seat ) => !seat.bot ).length === 1 && !( await Dom.confirm( I18n.get( "lobby.leave_last" ) ) ) ) return;
		try {
			await Api.gameDo( this.game.id , "leave" );
		} catch ( error ) {
			App.showError( error.message );
			return;
		}
		Dom.toast( Words.fill( "games.left_toast" , { name: name } ) , "ok" );
		Nav.go( "/games" );
	},

	// ---- the side panel ----------------------------------------------------------

	paneShown( pane ) {
		const node = Dom.get( "play-pane-" + pane );
		return node.classList.contains( "active" ) && node.offsetParent !== null;
	},

	// What the side panel says now, or nothing while it is away.
	paneText() {
		const pane = [ "players" , "log" ].find( ( name ) => this.paneShown( name ) );
		return pane ? Dom.get( "play-pane-" + pane ).textContent : "";
	},

	paneOpened() {
		this.renderSide();
		if ( this.paneShown( "chat" ) ) Chat.toEnd();
		Chat.seen();
		const box = Dom.get( "play-log" ).closest( ".play-panes" );
		if ( this.paneShown( "log" ) ) box.scrollTop = box.scrollHeight;
		else box.scrollTop = 0;
	},

	toggleSide() {
		if ( !Nav.wide.matches ) {
			bootstrap.Offcanvas.getOrCreateInstance( Dom.get( "play-side" ) ).toggle();
			return;
		}
		const hidden = document.documentElement.classList.toggle( "play-side-hidden" );
		try { window.localStorage.setItem( this.sideKey , hidden ? "hidden" : "shown" ); } catch ( error ) { /* this visit only */ }
		if ( !hidden ) this.paneOpened();
	},

	closeSide() {
		const panel = bootstrap.Offcanvas.getInstance( Dom.get( "play-side" ) );
		if ( panel ) panel.hide();
	},

	renderSide() {
		const game = this.game;
		if ( !game ) return;
		const lobby = game.status === "lobby";
		Dom.show( Dom.get( "play-undo-group" ) , game.may_undo && !lobby );
		// At the slowest speeds these wait for the move to be shown.
		if ( !Table.running || !Steady.beat() ) {
			Dom.get( "play-undo" ).disabled = !game.can_undo;
			Dom.get( "play-redo" ).disabled = !game.can_redo;
		}
		this.renderManage();
		this.renderPlayers();
		this.renderLog();
		this.renderOptions();
	},

	renderPlayers() {
		const game = this.game;
		const view = game.status === "lobby" ? null : Table.shown;
		const manage = this.canManage() && game.status === "playing";
		Dom.get( "play-players" ).replaceChildren( ...game.seats.map( ( seat , index ) => {
			const player = view && view.players[ index ];
			const badges = [
				seat.user_id === this.me.id && Dom.badge( I18n.get( "games.you_badge" ) , "primary" ),
				seat.user_id === game.host_id && Dom.badge( I18n.get( "games.host_badge" ) , "secondary" ),
				seat.bot && Dom.badge( Words.fill( "games.bot_level" , { level: I18n.get( "games.levels." + seat.level ) } ) , "info" ),
				player && player.auto && Dom.badge( I18n.get( "play.auto_badge" ) , "info" ),
			].filter( Boolean );
			const stalls = view ? Board.spaces.map( ( space , at ) => ( view.owners[ at ] === index ? Board.name( at ) : null ) ).filter( Boolean ) : [];
			const write = !seat.bot && seat.user_id !== this.me.id && Avatar.people.has( seat.user_id ) && Dom.el( "a" , { class: "btn btn-sm btn-link ms-auto" , attrs: { href: "/messages/" + seat.user_id , "data-write": "" , "aria-label": Words.fill( "direct.write" , { name: seat.name } ) , title: Words.fill( "direct.write" , { name: seat.name } ) } , children: [ Dom.el( "i" , { class: "bi bi-envelope" , attrs: { "aria-hidden": "true" } } ) ] } );
			let swap = null;
			if ( manage && seat.user_id !== this.me.id && ( !seat.bot || seat.human ) ) {
				swap = Dom.el( "button" , { class: "btn btn-sm btn-outline-secondary" , text: I18n.get( seat.bot ? "play.seat_back" : "play.seat_bot" ) , attrs: { type: "button" , "data-write": "" } , on: { click: () => this.act( "seat-bot" , { seat: index , bot: !seat.bot } ) } } );
			}
			const small = ( label , run , look ) => Dom.el( "button" , { class: "btn btn-sm " + ( look || "btn-outline-secondary" ) , text: I18n.get( label ) , attrs: { type: "button" , "data-write": "" } , on: { click: run } } );
			const asking = game.requests.filter( ( request ) => request.seat === index );
			let ask = null;
			if ( asking.some( ( request ) => request.user_id === this.me.id ) ) ask = small( "play.request_cancel" , () => this.act( "seat-request/cancel" ) );
			else if ( game.status === "playing" && seat.bot && !this.mySeat() && ( seat.human == null || seat.human === this.me.id ) ) ask = small( game.host_id === this.me.id ? "play.request_take" : "play.request" , () => this.act( "seat-request" , { seat: index } ) );
			const answers = manage ? asking.filter( ( request ) => request.user_id !== this.me.id ).map( ( request ) => Dom.el( "div" , { class: "seat-request" , children: [
				Dom.el( "span" , { class: "small" , text: Words.fill( "play.request_line" , { name: request.name } ) } ),
				small( "play.request_accept" , () => this.answer( request , true ) , "btn-primary" ),
				small( "play.request_decline" , () => this.answer( request , false ) ),
			] } ) ) : [];
			return Dom.el( "li" , { class: "list-group-item px-0 d-flex gap-2" , children: [
				Art.face( seat.character , "player-face" ),
				Dom.el( "div" , { class: "min-w-0 flex-grow-1" , children: [
					Dom.el( "div" , { class: "d-flex flex-wrap align-items-center gap-1" , children: [ !seat.bot && Avatar.of( seat.user_id , seat.name , "xs" ) , Dom.el( "strong" , { class: "text-truncate" , text: seat.name } ) , ...badges , write ].filter( Boolean ) } ),
					player && Dom.el( "div" , { class: "d-flex align-items-center gap-2" , children: [ Art.money( player.cash ) , Dom.el( "span" , { class: "small text-body-secondary" , text: Words.fill( player.signs === 1 ? "table.signs_one" : "table.signs" , { count: player.signs } ) } ) ] } ),
					stalls.length > 0 && Dom.el( "div" , { class: "small text-body-secondary" , text: stalls.join( ", " ) } ),
					swap,
					ask,
					...answers,
				].filter( Boolean ) } ),
			] } );
		} ) );
	},

	renderLog() {
		const list = Dom.get( "play-log" );
		const view = this.game.status === "lobby" ? null : Table.shown;
		if ( !view ) {
			list.replaceChildren( Dom.el( "li" , { class: "text-body-secondary" , text: I18n.get( "play.log_empty" ) } ) );
			return;
		}
		const box = list.closest( ".play-panes" );
		const atEnd = this.paneShown( "log" ) && box.scrollHeight - box.scrollTop - box.clientHeight < 60;
		list.replaceChildren( ...view.log.filter( ( entry ) => entry.v <= view.version && ( entry.kind !== "moved" || entry.args.carried ) ).map( ( entry ) => {
			const player = entry.seat == null ? null : view.players[ entry.seat ];
			return Dom.el( "li" , { class: "log-line" + ( entry.kind === "rolled" ? " is-roll" : "" ) , children: [
				player ? Art.face( player.character , "chat-face" ) : Dom.el( "span" , { class: "chat-face" } ),
				Dom.el( "span" , { text: Words.line( entry , view.players ) } ),
			] } );
		} ) );
		if ( atEnd ) box.scrollTop = box.scrollHeight;
	},

	// ---- options -------------------------------------------------------------------

	initOptions() {
		Games.fillPaces( Dom.get( "option-pace" ) );
		Games.fillClosings( Dom.get( "option-closing" ) );
		Dom.get( "option-pace" ).addEventListener( "change" , ( event ) => this.act( "options" , { pace_ms: Number( event.target.value ) } ) );
		Dom.get( "option-closing" ).addEventListener( "change" , ( event ) => this.act( "options" , { closing: Number( event.target.value ) } ) );
		Dom.get( "option-undo-all" ).addEventListener( "change" , ( event ) => this.act( "options" , { undo_all: event.target.checked } ) );
		Dom.get( "option-ask-buy" ).addEventListener( "change" , ( event ) => this.act( "options" , { ask_buy: event.target.checked } ) );
		Dom.get( "option-practice" ).addEventListener( "change" , ( event ) => this.act( "options" , { practice: event.target.checked } ) );
		Dom.onPress( Dom.get( "option-pause" ) , () => this.act( "pause" , { paused: !this.game.paused } ) );
		Dom.get( "option-auto" ).addEventListener( "change" , ( event ) => this.act( "autoplay" , { on: event.target.checked } ) );
		Dom.onPress( Dom.get( "option-replay" ) , () => {
			this.closeSide();
			return Replay.enter();
		} );
		const reload = () => this.load();
		Dom.onPress( Dom.get( "option-rename" ) , () => Games.rename( this.game , reload ) );
		Dom.onPress( Dom.get( "option-restart" ) , () => Games.restart( this.game , reload ) );
		Dom.onPress( Dom.get( "option-end" ) , () => Games.end( this.game , reload ) );
		Dom.onPress( Dom.get( "option-delete" ) , async () => { if ( await Games.remove( this.game ) ) Nav.go( "/games" ); } );
	},

	renderOptions() {
		const game = this.game;
		const manage = this.canManage();
		const playing = game.status === "playing";
		const seat = Table.live && Table.live.you != null ? Table.live.players[ Table.live.you ] : null;
		Dom.show( Dom.get( "option-table" ) , manage && game.status !== "finished" );
		Dom.get( "option-pace" ).value = String( game.pace_ms );
		Dom.get( "option-closing" ).value = String( game.closing );
		Dom.get( "option-undo-all" ).checked = game.undo_all;
		Dom.get( "option-ask-buy" ).checked = game.ask_buy;
		Dom.get( "option-practice" ).checked = game.practice === true;
		Dom.show( Dom.get( "option-pause" ) , playing && Boolean( seat || manage ) );
		Dom.text( Dom.get( "option-pause" ) , I18n.get( game.paused ? "play.unpause" : "play.pause" ) );
		Dom.show( Dom.get( "option-auto-row" ) , playing && Boolean( seat ) );
		if ( seat ) Dom.get( "option-auto" ).checked = seat.auto;
		Dom.show( Dom.get( "option-replay" ) , game.status !== "lobby" );
		Dom.show( Dom.get( "option-rename" ) , manage );
		Dom.show( Dom.get( "option-end" ) , manage && playing );
		Dom.show( Dom.get( "option-restart" ) , manage && game.status !== "lobby" );
		Dom.show( Dom.get( "option-delete" ) , manage );
	},

	// Undo and redo at a table are the game's moves; anywhere else, the page's.
	key( what ) {
		if ( Nav.current() !== "play" || !this.game || !this.game.may_undo || this.game.status === "lobby" || Table.replaying ) return false;
		if ( this.game[ "can_" + what ] ) this.act( what );
		return true;
	},
};

// The template's own two shortcuts, with the table's moves first.
Shortcuts.register( Object.assign( {} , Shortcuts.find( "undo" ) , { run: () => { if ( !Play.key( "undo" ) ) Undo.undo(); } } ) );
Shortcuts.register( Object.assign( {} , Shortcuts.find( "redo" ) , { run: () => { if ( !Play.key( "redo" ) ) Undo.redo(); } } ) );
