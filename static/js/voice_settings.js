// The Voice and answers screen, for the player's assistants: who talks, how, the
// answers, and how today went, each on its own tab. It is away from the table on
// purpose, so nothing here is ever near Yes and No. The three choices that matter
// most during a game are in the table's options too.
const VoiceSettings = {
	steps: [ "less" , "normal" , "more" ],
	modes: [ "usual" , "more_time" , "one_ask" , "easy" , "no_limit" ],
	notes: [ "means_yes" , "means_no" , "talk" , "cheer" , "avoid" , "other" ],
	may: [ "modes" , "pace" , "notes" , "pause" , "undo" , "moves" , "tables" , "chat" ],
	// The notes as the server has them, so a refresh leaves alone what is being typed.
	saved: {},
	// The style as shown, for the same reason, and which changes hold: always or game.
	savedStyle: {},
	words: [ "hello" , "praise" , "ask_roll_words" , "ask_place_words" ],
	// Button groups that save at once: the group's id, the style field, its values, its texts.
	choices: [
		[ "voice-energy" , "energy" , [ "calm" , "warm" , "excited" ] , "voice.talks.energy_" ],
		[ "voice-encouragement" , "encouragement" , [ "none" , "some" , "a_lot" ] , "voice.talks.encouragement_" ],
		[ "voice-narration" , "narration" , [ "lively" , "short" ] , "voice.talks.narration_" ],
		[ "voice-kind" , "style" , [ "mix" , "ask" , "lead" , "remind" , "cheer" ] , "voice.talks.kind_" ],
		[ "voice-player" , "player" , [ "clear" , "repeats" , "sounds" ] , "voice.talks.player_" ],
		[ "voice-roll-no" , "roll_no" , [ "ask_again" , "pause" ] , "voice.talks.roll_no_" ],
	],
	// The same for the account's own settings.
	switches: [
		[ "voice-talker" , "talker" , [ "agent" , "call" , "device" , "nobody" ] , "voice.talker." ],
		[ "voice-sync" , "sync" , [ "board_waits" , "voice_keeps_up" ] , "voice.sync." ],
	],
	// Those of both that the table's options have as well, each with its select.
	atTable: [ "voice-talker" , "voice-narration" , "voice-sync" ],
	// The notes each form has.
	forms: { "agent-form": [ "talk" , "cheer" , "avoid" , "other" ] , "agent-form-answers": [ "means_yes" , "means_no" ] },
	players: [ "clear" , "repeats" , "sounds" ],
	hold: "always",
	// The games being played with this player in them.
	tables: [],
	fillWords: false,
	// The player type the starter text is for, and whether it has been fetched.
	starterPlayer: null,
	starterLoaded: false,

	init() {
		Dom.get( "voice-on" ).addEventListener( "change" , ( event ) => this.save( { on: event.target.checked } ) );
		Dom.get( "voice-ask-roll" ).addEventListener( "change" , ( event ) => this.save( { ask_roll: event.target.checked } ) );
		Dom.get( "voice-aloud" ).addEventListener( "change" , ( event ) => {
			Voice.setAloud( event.target.checked );
			this.render();
		} );
		Dom.get( "voice-try" ).addEventListener( "click" , () => this.tryVoice() );
		Dom.get( "voice-pick" ).addEventListener( "change" , ( event ) => {
			Speech.setPick( event.target.value );
			this.tryVoice();
		} );
		Dom.get( "voice-connector-url" ).value = window.location.origin + "/mcp?tools=play";
		Dom.get( "voice-connector-copy" ).addEventListener( "click" , () => this.copyAddress() );
		Dom.get( "voice-starter-copy" ).addEventListener( "click" , () => this.copyStarter() );
		Dom.get( "voice-starter-player" ).replaceChildren( ...this.players.map( ( player ) => Dom.el( "button" , {
			class: "btn btn-outline-primary" , text: I18n.get( "voice.talks.player_" + player ) , attrs: { type: "button" , "data-value": player } ,
			on: { click: () => this.pickStarter( player ) } ,
		} ) ) );
		Dom.get( "voice-hold" ).replaceChildren( ...[ "always" , "game" ].map( ( hold ) => Dom.el( "button" , {
			class: "btn btn-outline-primary" , text: I18n.get( "voice.talks.hold_" + hold ) , attrs: { type: "button" , "data-value": hold } ,
			on: { click: () => { this.hold = hold; this.render(); } } ,
		} ) ) );
		this.choices.forEach( ( [ id , field , values , key ] ) => {
			Dom.get( id ).replaceChildren( ...values.map( ( value ) => Dom.el( "button" , {
				class: "btn btn-outline-primary" , text: I18n.get( key + value ) , attrs: { type: "button" , "data-value": value } ,
				on: { click: () => this.style( { [ field ]: value } ) } ,
			} ) ) );
		} );
		this.switches.forEach( ( [ id , field , values , key ] ) => {
			Dom.get( id ).replaceChildren( ...values.map( ( value ) => Dom.el( "button" , {
				class: "btn btn-outline-primary" , text: I18n.get( key + value ) , attrs: { type: "button" , "data-value": value } ,
				on: { click: () => this.save( { [ field ]: value } ) } ,
			} ) ) );
		} );
		Dom.get( "voice-simple" ).addEventListener( "change" , ( event ) => this.style( { simple: event.target.checked } ) );
		Dom.onSubmit( Dom.get( "voice-name-form" ) , ( event ) => this.addName( event ) );
		Dom.get( "voice-own-name" ).addEventListener( "change" , ( event ) => this.style( { say_account_name: event.target.checked } ) );
		Dom.onSubmit( Dom.get( "voice-style-form" ) , ( event ) => this.saveWords( event ) );
		Dom.get( "voice-style-keep" ).addEventListener( "click" , () => this.settle( "keep" ) );
		Dom.get( "voice-style-drop" ).addEventListener( "click" , () => this.settle( "drop" ) );
		Dom.get( "voice-wait-seconds" ).addEventListener( "change" , ( event ) => this.waitSeconds( event.target ) );
		Dom.get( "voice-mode" ).replaceChildren( ...this.modes.map( ( mode ) => Dom.el( "button" , {
			class: "btn btn-outline-primary" , text: I18n.get( "voice.modes." + mode ) , attrs: { type: "button" , "data-mode": mode } ,
			on: { click: () => this.run( () => Api.setVoiceMode( mode ) ) } ,
		} ) ) );
		Dom.get( "agent-may" ).replaceChildren( ...this.may.map( ( name ) => Dom.el( "div" , { class: "form-check form-switch" , children: [
			Dom.el( "input" , { class: "form-check-input" , attrs: { type: "checkbox" , role: "switch" , id: "agent-may-" + name } , on: { change: ( event ) => this.run( () => Api.setAgentInstructions( { [ "may_" + name ]: event.target.checked } ) ) } } ),
			Dom.el( "label" , { class: "form-check-label" , text: I18n.get( "voice.may." + name ) , attrs: { for: "agent-may-" + name } } ),
		] } ) ) );
		Object.entries( this.forms ).forEach( ( [ id , names ] ) => Dom.onSubmit( Dom.get( id ) , ( event ) => this.saveNotes( event , names ) ) );
		this.initAtTable();
		Speech.onVoices = () => this.renderVoices();
		this.renderVoices();
		[ "speech" , "wait" , "asks" ].forEach( ( name ) => {
			Dom.get( "voice-" + name ).replaceChildren( ...this.steps.map( ( step ) => Dom.el( "button" , {
				class: "btn btn-outline-primary" , text: I18n.get( "voice.steps." + name + "_" + step ) , attrs: { type: "button" , "data-write": "" } ,
				on: { click: () => this.pace( { [ name ]: step } ) } ,
			} ) ) );
		} );
		SilenceSettings.init();
		Dom.show( Dom.get( "voice-settings-panel" ) , true );
		window.addEventListener( "nav" , () => { if ( Nav.current() === "voice" ) this.refresh(); } );
		Changes.watch( "voice" , { screen: "voice" , refresh: () => this.refresh() } );
	},

	// ---- at the table ---------------------------------------------------------------

	initAtTable() {
		this.eachAtTable( ( select , field , values , key , isStyle ) => {
			Games.fill( select , values , ( value ) => I18n.get( key + value ) );
			select.addEventListener( "change" , () => {
				const change = { [ field ]: select.value };
				if ( !isStyle ) this.save( change );
				else this.run( () => Api.setVoiceStyle( Object.assign( change , this.here( field ) ? { game_id: Table.game.id , keep: false } : { keep: true } ) ) );
			} );
		} );
	},

	eachAtTable( work ) {
		[ ...this.switches , ...this.choices ].filter( ( [ id ] ) => this.atTable.includes( id ) ).forEach( ( [ id , field , values , key ] ) => {
			work( Dom.get( id.replace( "voice-" , "option-" ) ) , field , values , key , this.choices.some( ( [ other ] ) => other === id ) );
		} );
	},

	// What the open table has for itself alone, if anything.
	here( field ) {
		const change = Voice.settings && Voice.settings.game_change;
		return change && Table.game && change.game_id === Table.game.id ? change.change[ field ] : null;
	},

	renderAtTable( settings ) {
		Dom.show( Dom.get( "option-voice" ) , settings.on );
		this.eachAtTable( ( select , field , values , key , isStyle ) => {
			const value = isStyle ? this.here( field ) || settings.style[ field ] : settings[ field ];
			select.value = value;
			Dom.text( Dom.get( select.id + "-help" ) , I18n.get( isStyle ? key.replace( /_$/ , "_help." ) + value : key + "help." + value ) );
		} );
	},

	// ---- the screen -----------------------------------------------------------------

	// The running table that "only this game" means: the one last open on this
	// page, else the one that has a change already, else the newest.
	table() {
		const change = Voice.settings && Voice.settings.game_change;
		const at = ( id ) => this.tables.find( ( game ) => game.id === id );
		return at( Play.lastId ) || ( change && at( change.game_id ) ) || this.tables[ 0 ] || null;
	},

	// Where a style change goes: from now on, or only the open table.
	scope() {
		const table = this.table();
		return this.hold === "game" && table ? { game_id: table.id , keep: false } : { keep: true };
	},

	async style( change ) { await this.run( () => Api.setVoiceStyle( Object.assign( {} , change , this.scope() ) ) ); },

	// The nicknames as they are shown, which is the list a change starts from.
	names() { return this.savedStyle.nicknames || []; },

	async addName( event ) {
		event.preventDefault();
		const input = Dom.get( "voice-name-new" );
		const name = input.value.trim();
		if ( !name ) return;
		await this.style( { add_nickname: name } );
		if ( this.names().some( ( had ) => had.toLowerCase() === name.toLowerCase() ) ) input.value = "";
		input.focus();
	},

	// A box left empty takes its name off the list.
	async editName( at , name ) {
		await this.style( { nicknames: this.names().map( ( had , each ) => each === at ? name.trim() : had ).filter( Boolean ) } );
	},

	renderNames( style ) {
		const list = Dom.get( "voice-names" );
		// What is being typed in the list is left alone.
		if ( !( list.contains( document.activeElement ) && document.activeElement.matches( "input" ) ) ) {
			list.replaceChildren( ...style.nicknames.map( ( name , at ) => Dom.el( "li" , { class: "input-group" , children: [
				Dom.el( "input" , { class: "form-control" , attrs: { type: "text" , maxlength: "40" , value: name , "aria-label": I18n.get( "voice.talks.name_one" ) } , on: {
					change: ( event ) => this.editName( at , event.target.value ),
					keydown: ( event ) => { if ( event.key === "Enter" ) event.target.blur(); },
				} } ),
				Dom.el( "button" , { class: "btn btn-outline-secondary" , attrs: { type: "button" , "aria-label": Words.fill( "voice.talks.name_remove" , { name: name } ) } , on: { click: () => this.editName( at , "" ) } , children: [ Dom.el( "i" , { class: "bi bi-x-lg" , attrs: { "aria-hidden": "true" } } ) ] } ),
			] } ) ) );
		}
		Dom.show( Dom.get( "voice-own-name-box" ) , style.nicknames.length > 0 );
		Dom.get( "voice-own-name" ).checked = style.say_account_name;
		Dom.text( Dom.get( "voice-own-name-label" ) , Words.fill( "voice.talks.name_own" , { name: Games.me.display_name } ) );
	},

	async settle( change ) {
		const was = Voice.settings && Voice.settings.game_change;
		if ( was ) await this.run( () => Api.setVoiceStyle( { game_id: was.game_id , change: change } ) );
	},

	async saveWords( event ) {
		event.preventDefault();
		const typed = this.words.map( ( name ) => [ name , Dom.get( "voice-style-" + name ).value.trim() ] );
		// Only what is new, so that a change for one game holds nothing else there.
		const words = Object.fromEntries( typed.filter( ( [ name , text ] ) => text !== ( this.savedStyle[ name ] || "" ) ) );
		if ( Object.keys( words ).length === 0 ) {
			Dom.toast( I18n.get( "ui.unchanged" ) , "ok" );
			return;
		}
		try {
			await Api.setVoiceStyle( Object.assign( words , this.scope() ) );
			this.fillWords = true;
			Dom.toast( I18n.get( "ui.saved" ) , "ok" );
		} catch ( error ) {
			// The server names the field; the screen has a label for it.
			const field = this.words.find( ( name ) => error.message.startsWith( name + " " ) );
			App.showError( field ? I18n.get( "voice.talks." + field ) + error.message.slice( field.length ) : error.message );
		}
		await this.refresh();
		this.fillWords = false;
	},

	async waitSeconds( input ) {
		const seconds = Math.round( Number( input.value ) );
		if ( seconds >= 3 && seconds <= 60 ) await this.pace( { wait_seconds: seconds } );
		else this.render( true );
	},

	pickStarter( player ) {
		this.starterPlayer = player;
		this.render();
		return this.loadStarter();
	},

	async loadStarter() {
		try {
			const out = await Api.voiceStarter( this.starterPlayer || ( Voice.settings && Voice.settings.style.player ) || "clear" );
			Dom.text( Dom.get( "voice-agent-guide" ) , out.text );
			this.starterLoaded = true;
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	async copyStarter() {
		if ( !this.starterLoaded ) await this.loadStarter();
		await Dom.copy( Dom.get( "voice-agent-guide" ) );
	},

	async copyAddress() {
		const input = Dom.get( "voice-connector-url" );
		try {
			await navigator.clipboard.writeText( input.value );
			Dom.toast( I18n.get( "ui.copied" ) , "ok" );
		} catch ( error ) {
			input.select();
			Dom.toast( I18n.get( "ui.copy_hint" ) , "ok" );
		}
	},

	tryVoice() { Speech.say( I18n.get( "voice.try_text" ) , Voice.settings ? Voice.settings.pace.speech_rate : null ); },

	// Every voice this browser has, the English ones first.
	renderVoices() {
		const option = ( value , text ) => Dom.el( "option" , { text: text , attrs: { value: value } } );
		const isEnglish = ( voice ) => Speech.lang( voice ).toLowerCase().startsWith( "en" );
		const group = ( label , voices ) => {
			const sorted = voices.slice().sort( ( a , b ) => Speech.lang( a ).localeCompare( Speech.lang( b ) ) || a.name.localeCompare( b.name ) );
			return Dom.el( "optgroup" , { attrs: { label: I18n.get( label ) } , children: sorted.map( ( voice ) =>
				option( voice.voiceURI , Words.fill( voice.localService === false ? "voice.pick_online" : "voice.pick_one" , { name: voice.name , lang: Speech.lang( voice ) } ) ) ) } );
		};
		const groups = [ group( "voice.pick_english" , Speech.voices.filter( isEnglish ) ) , group( "voice.pick_other" , Speech.voices.filter( ( voice ) => !isEnglish( voice ) ) ) ];
		const select = Dom.get( "voice-pick" );
		select.replaceChildren( option( "" , I18n.get( "voice.pick_auto" ) ) , ...groups.filter( ( one ) => one.children.length ) );
		select.value = Speech.picked() ? Speech.pick : "";
		select.disabled = Dom.get( "voice-try" ).disabled = !Speech.supported();
	},

	async saveNotes( event , names ) {
		event.preventDefault();
		const notes = Object.fromEntries( names.map( ( name ) => [ name , Dom.get( "agent-" + name ).value.trim() ] ) );
		try {
			const out = await Api.setAgentInstructions( notes );
			names.forEach( ( name ) => { Dom.get( "agent-" + name ).value = out.notes[ name ]; } );
			this.renderAgent( out );
			Dom.toast( I18n.get( "ui.saved" ) , "ok" );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	renderAgent( out ) {
		this.notes.forEach( ( name ) => {
			const field = Dom.get( "agent-" + name );
			if ( field.value === ( this.saved[ name ] || "" ) ) field.value = out.notes[ name ];
		} );
		this.saved = out.notes;
		Dom.text( Dom.get( "voice-guide" ) , out.guide );
		this.may.forEach( ( name ) => { Dom.get( "agent-may-" + name ).checked = out.may[ name ]; } );
	},

	// What each agent has set for itself, with a way back to the settings for everyone.
	renderOwn( agents ) {
		Dom.show( Dom.get( "agent-own-none" ) , agents.length === 0 );
		const line = ( label , value ) => Dom.el( "div" , { text: Words.fill( "voice.own_line" , { name: I18n.get( label ) , value: value } ) } );
		Dom.get( "agent-own" ).replaceChildren( ...agents.map( ( agent ) => {
			const tone = this.choices.filter( ( [ , field ] ) => agent.style[ field ] ).map( ( [ , field , , key ] ) => line( "voice.own_field." + field , I18n.get( key + agent.style[ field ] ) ) );
			const simple = agent.style.simple == null ? [] : [ line( "voice.own_field.simple" , I18n.get( agent.style.simple ? "voice.own_simple_on" : "voice.own_simple_off" ) ) ];
			const notes = [ "talk" , "cheer" , "other" ].filter( ( name ) => agent.notes[ name ] ).map( ( name ) => line( "voice.notes." + name , agent.notes[ name ] ) );
			const game = agent.only_one_game ? [ Dom.el( "div" , { text: I18n.get( "voice.own_game" ) } ) ] : [];
			return Dom.el( "li" , { class: "d-flex flex-column gap-1" , children: [
				Dom.el( "strong" , { text: agent.name } ), ...tone , ...simple , ...notes , ...game ,
				Dom.el( "div" , { children: [ Dom.el( "button" , { class: "btn btn-sm btn-outline-secondary" , text: Words.fill( "voice.own_reset" , { name: agent.name } ) , attrs: { type: "button" } , on: { click: () => this.run( () => Api.resetAgent( agent.key_id ) ) } } ) ] } ),
			] } );
		} ) );
	},

	async save( change ) { await this.run( () => Api.setVoice( change ) ); },
	async pace( change ) { await this.run( () => Api.setVoicePace( change ) ); },

	async run( work ) {
		try {
			await work();
		} catch ( error ) {
			App.showError( error.message );
		}
		await this.refresh();
	},

	async refresh() {
		try {
			const [ today , agent , games , own ] = await Promise.all( [ Api.voiceDay() , Api.agentInstructions() , Api.games() , Api.agentsOwn() ] );
			this.tables = games.games.filter( ( game ) => game.status === "playing" && game.seats.some( ( seat ) => seat.user_id === Games.me.id ) );
			await Voice.load();
			this.renderDay( today.day , today.heard || [] );
			this.renderAgent( agent );
			SilenceSettings.renderNote( agent.notes );
			SilenceSettings.renderQuiet( today.quiet || [] );
			this.renderOwn( own.agents );
			await this.loadStarter();
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	seconds( ms ) { return ms == null ? "–" : Words.fill( "voice.seconds" , { count: ( ms / 1000 ).toFixed( 1 ) } ); },

	// Marks the one button of a group that is on.
	mark( group , value ) {
		Dom.get( group ).querySelectorAll( "button" ).forEach( ( button ) => {
			const on = button.dataset.value === value;
			button.classList.toggle( "active" , on );
			button.setAttribute( "aria-pressed" , String( on ) );
		} );
	},

	renderStyle( settings ) {
		const table = this.table();
		if ( !table ) this.hold = "always";
		const change = settings.game_change;
		const here = this.hold === "game" && change && table && change.game_id === table.id ? change.change : {};
		const style = Object.assign( {} , settings.style , here );
		this.mark( "voice-hold" , this.hold );
		Dom.get( "voice-hold" ).querySelector( '[data-value="game"]' ).disabled = !table;
		Dom.text( Dom.get( "voice-hold-help" ) , !table ? I18n.get( "voice.talks.hold_game_help" ) : this.hold === "game" ? Words.fill( "voice.talks.hold_game_named" , { game: table.name } ) : I18n.get( "voice.talks.hold_always_help" ) );
		Dom.show( Dom.get( "voice-style-notice" ) , Boolean( change ) );
		this.words.forEach( ( name ) => {
			const field = Dom.get( "voice-style-" + name );
			if ( this.fillWords || field.value === ( this.savedStyle[ name ] || "" ) ) field.value = style[ name ] || "";
		} );
		this.savedStyle = style;
		this.renderNames( style );
		this.choices.forEach( ( [ id , field ] ) => this.mark( id , style[ field ] ) );
		Dom.get( "voice-simple" ).checked = style.simple === true;
		// The two choices on the Answers tab follow "Changes hold" of the other tab.
		Dom.show( Dom.get( "voice-answers-hold" ) , this.hold === "game" );
		if ( this.hold === "game" ) Dom.text( Dom.get( "voice-answers-hold" ) , Words.fill( "voice.answers_hold" , { game: table.name } ) );
		Dom.text( Dom.get( "voice-player-help" ) , I18n.get( "voice.talks.player_help." + style.player ) );
		if ( !this.starterPlayer ) this.starterPlayer = style.player;
		this.mark( "voice-starter-player" , this.starterPlayer );
	},

	render( force ) {
		const settings = Voice.settings;
		if ( !settings ) return;
		this.renderStyle( settings );
		SilenceSettings.render( force );
		const seconds = Dom.get( "voice-wait-seconds" );
		if ( force || document.activeElement !== seconds ) seconds.value = settings.pace.wait_ms ? String( Math.round( settings.pace.wait_ms / 1000 ) ) : "";
		Dom.get( "voice-on" ).checked = settings.on;
		this.switches.forEach( ( [ id , field , values , key ] ) => {
			this.mark( id , settings[ field ] );
			Dom.text( Dom.get( id + "-help" ) , I18n.get( key + "help." + settings[ field ] ) );
		} );
		[ "agent" , "call" , "device" ].forEach( ( talker ) => Dom.show( Dom.get( "voice-setup-" + talker ) , settings.talker === talker ) );
		this.renderAtTable( settings );
		Dom.text( Dom.get( "voice-narration-help" ) , I18n.get( "voice.talks.narration_help." + settings.style.narration ) );
		Dom.get( "voice-ask-roll" ).checked = settings.ask_roll;
		Dom.get( "voice-aloud" ).checked = Voice.aloud;
		Dom.get( "voice-aloud" ).disabled = !Speech.supported();
		Dom.show( Dom.get( "voice-unsupported" ) , !Speech.supported() );
		Dom.get( "voice-mode" ).querySelectorAll( "button" ).forEach( ( button ) => {
			const on = button.dataset.mode === settings.pace.mode;
			button.classList.toggle( "active" , on );
			button.setAttribute( "aria-pressed" , String( on ) );
		} );
		Dom.text( Dom.get( "voice-mode-help" ) , I18n.get( "voice.modes_help." + settings.pace.mode ) );
		Dom.text( Dom.get( "voice-speech-now" ) , Words.fill( "voice.speech_now" , { percent: Math.round( settings.pace.speech_rate / 0.9 * 100 ) } ) );
		Dom.text( Dom.get( "voice-wait-now" ) , this.seconds( settings.pace.wait_ms ) );
		Dom.text( Dom.get( "voice-asks-now" ) , I18n.get( { 0: "voice.asks_until" , 1: "voice.asks_one" , 3: "voice.asks_three" }[ settings.pace.asks ] || "voice.asks_two" ) );
	},

	renderDay( day , heard ) {
		const rows = [ [ "questions" , day.questions ] , [ "yes" , day.yes ] , [ "no" , day.no ] , [ "silences" , day.silences ] , [ "late" , day.late ] , [ "by_assistant" , day.by_assistant ] , [ "prompted" , day.prompted || 0 ] , [ "usual" , this.seconds( day.usual_answer_ms ) ] , [ "longest" , this.seconds( day.longest_answer_ms ) ] ];
		Dom.get( "voice-day" ).replaceChildren( ...rows.map( ( [ name , value ] ) => Dom.el( "div" , { class: "d-flex justify-content-between gap-3 py-1 border-bottom" , children: [
			Dom.el( "dt" , { class: "fw-normal" , text: I18n.get( "voice.day." + name ) } ),
			Dom.el( "dd" , { class: "mb-0 fw-semibold" , text: String( value ) } ),
		] } ) ) );
		Dom.show( Dom.get( "voice-heard-box" ) , heard.length > 0 );
		Dom.get( "voice-heard" ).replaceChildren( ...heard.slice().reverse().map( ( one ) => Dom.el( "li" , { class: "d-flex flex-wrap align-items-center gap-2" , children: [
			Dom.el( "span" , { class: "text-body-secondary" , children: [ Dom.when( one.at ) ] } ),
			Dom.el( "span" , { text: I18n.get( "voice.heard.kind." + one.kind ) } ),
			Dom.el( "strong" , { text: I18n.get( "voice.heard.answer." + one.answer ) } ),
			...( one.heard ? [ Dom.el( "span" , { text: Words.fill( "voice.heard.quoted" , { heard: one.heard } ) } ) ] : [] ),
			...( one.how === "words" || one.how === "hidden" ? [ Dom.el( "span" , { class: "badge text-bg-info" , text: I18n.get( "voice.heard.how." + one.how ) } ) ] : [] ),
			...( one.prompted ? [ Dom.el( "span" , { class: "badge text-bg-secondary" , text: I18n.get( "voice.heard.prompted" ) } ) ] : [] ),
		] } ) ) );
	},
};
