// The Script tab of the Voice and answers screen: what the voice says on the
// player's turn, line after line, how long it waits after each one, and what
// comes after the list. It is the only place for both. Every choice saves at once.
const ScriptSettings = {
	kinds: [ "roll" , "stall" ],
	// Whose words show. The pauses are the same for both.
	kind: "roll",
	most: 8,
	// The lines behind the rows, with the words of the other kind too.
	lines: [],
	// How often the list repeats when that is picked again.
	repeats: 3,
	// Changes on their way. The rows stay as they are until the last one is back.
	saving: 0,
	// The server refused the last change: what was typed stays, to be put right.
	refused: false,

	init() {
		Dom.get( "script-kind" ).replaceChildren( ...this.kinds.map( ( kind ) => Dom.el( "button" , {
			class: "btn btn-outline-primary" , text: I18n.get( "voice.script_tab.kind_" + kind ) , attrs: { type: "button" , "data-value": kind } , on: { click: () => this.show( kind ) } ,
		} ) ) );
		Dom.get( "script-add" ).addEventListener( "click" , () => this.change( ( lines ) => lines.concat( { roll: "" , stall: "" , wait_seconds: 15 } ) , this.lines.length , "words" ) );
		Dom.get( "script-after-repeat" ).addEventListener( "change" , () => this.save( { repeats: this.repeats } ) );
		Dom.get( "script-after-play" ).addEventListener( "change" , () => this.save( { repeats: 0 } ) );
		const repeats = Dom.get( "script-repeats" );
		repeats.addEventListener( "change" , () => {
			const number = Math.round( Number( repeats.value ) );
			if ( number >= 1 && number <= 20 ) this.save( { repeats: number } );
			else this.render( true );
		} );
		[ "yes_words" , "heard_words" ].forEach( ( name ) => Dom.get( "script-" + name ).addEventListener( "change" , ( event ) => this.save( { [ name ]: event.target.value.trim() } ) ) );
		Dom.get( "voice-backup" ).addEventListener( "change" , ( event ) => this.save( { backup: event.target.checked } ) );
	},

	show( kind ) {
		this.lines = this.read();
		this.kind = kind;
		this.draw();
		this.render();
	},

	async save( change ) {
		this.saving += 1;
		try {
			await Api.setScript( change );
			this.refused = false;
		} catch ( error ) {
			this.refused = true;
			App.showError( error.message );
		}
		this.saving -= 1;
		await VoiceSettings.refresh();
	},

	// The lines as they stand on the screen.
	read() {
		return Dom.all( "li" , Dom.get( "script-lines" ) ).map( ( row , at ) => Object.assign( {} , this.lines[ at ] , {
			[ this.kind ]: row.querySelector( '[data-part="words"]' ).value.trim() ,
			wait_seconds: Math.round( Number( row.querySelector( '[data-part="wait"]' ).value ) ) ,
		} ) );
	},

	saveLines() {
		this.lines = this.read();
		if ( this.lines.every( ( line ) => line.wait_seconds >= 1 && line.wait_seconds <= 300 ) ) return this.save( { lines: this.lines } );
		this.refused = true;
		App.showError( I18n.get( "voice.script_tab.wait_bad" ) );
		return Promise.resolve();
	},

	// Moves, adds or removes a line. That shows at once, and part of the row at
	// gets the focus.
	change( work , at , part ) {
		this.lines = work( this.read() );
		this.draw();
		const row = Dom.get( "script-lines" ).children[ Math.min( at , this.lines.length - 1 ) ];
		const button = row.querySelector( '[data-part="' + part + '"]' );
		( button.disabled ? row.querySelector( '[data-part="words"]' ) : button ).focus();
		return this.saveLines();
	},

	row( line , at , count ) {
		const name = ( key ) => Words.fill( "voice.script_tab." + key , { number: at + 1 } );
		const button = ( icon , key , disabled , work , to ) => {
			const made = Dom.el( "button" , { class: "btn btn-outline-secondary" , attrs: { type: "button" , "data-part": key , "aria-label": name( key ) , title: name( key ) } , on: { click: () => this.change( work , to , key ) } , children: [ Dom.el( "i" , { class: "bi " + icon , attrs: { "aria-hidden": "true" } } ) ] } );
			made.disabled = disabled;
			return made;
		};
		const swap = ( one , other ) => ( lines ) => {
			[ lines[ one ] , lines[ other ] ] = [ lines[ other ] , lines[ one ] ];
			return lines;
		};
		const changed = { change: () => this.saveLines() };
		const words = Dom.el( "textarea" , { class: "form-control" , attrs: { rows: "2" , maxlength: "300" , "data-part": "words" , "aria-label": name( "words" ) , placeholder: I18n.get( "voice.script_tab.empty_" + this.kind ) } , on: changed } );
		words.value = line[ this.kind ];
		return Dom.el( "li" , { class: "script-line" , children: [
			Dom.el( "span" , { class: "script-number" , text: String( at + 1 ) , attrs: { "aria-hidden": "true" } } ),
			words,
			Dom.el( "div" , { class: "input-group script-wait" , children: [
				Dom.el( "span" , { class: "input-group-text" , text: I18n.get( "voice.script_tab.then_wait" ) } ),
				Dom.el( "input" , { class: "form-control" , attrs: { type: "number" , min: "1" , max: "300" , step: "1" , inputmode: "numeric" , value: String( line.wait_seconds ) , "data-part": "wait" , "aria-label": name( "wait" ) } , on: changed } ),
				Dom.el( "span" , { class: "input-group-text" , text: I18n.get( "voice.script_tab.seconds" ) } ),
			] } ),
			Dom.el( "div" , { class: "btn-group script-buttons" , children: [
				button( "bi-arrow-up" , "up" , at === 0 , swap( at , at - 1 ) , at - 1 ),
				button( "bi-arrow-down" , "down" , at === count - 1 , swap( at , at + 1 ) , at + 1 ),
				button( "bi-x-lg" , "remove" , count === 1 , ( lines ) => lines.filter( ( one , each ) => each !== at ) , at ),
			] } ),
		] } );
	},

	draw() {
		Dom.get( "script-lines" ).replaceChildren( ...this.lines.map( ( line , at ) => this.row( line , at , this.lines.length ) ) );
		Dom.get( "script-add" ).disabled = this.lines.length >= this.most;
	},

	render( force ) {
		const script = Voice.settings && Voice.settings.script;
		if ( !script || this.saving > 0 ) return;
		VoiceSettings.mark( "script-kind" , this.kind );
		Dom.text( Dom.get( "script-kind-help" ) , I18n.get( "voice.script_tab.help_" + this.kind ) );
		// Rows that are being typed in, or that the server has refused, are left alone.
		const list = Dom.get( "script-lines" );
		const focused = document.activeElement;
		const isTyped = list.contains( focused ) && focused.matches( "input , textarea" );
		const isSame = ( one , other ) => one.roll === other.roll && one.stall === other.stall && one.wait_seconds === other.wait_seconds;
		const shown = this.read();
		const isCurrent = shown.length === script.lines.length && shown.every( ( line , at ) => isSame( line , script.lines[ at ] ) );
		if ( !isCurrent && !this.refused && ( !isTyped || shown.length !== script.lines.length ) ) {
			this.lines = script.lines;
			this.draw();
		}
		if ( script.repeats > 0 ) this.repeats = script.repeats;
		Dom.get( "script-after-repeat" ).checked = script.repeats > 0;
		Dom.get( "script-after-play" ).checked = script.repeats === 0;
		const fill = ( id , value ) => { if ( force || focused !== Dom.get( id ) ) Dom.get( id ).value = value; };
		fill( "script-repeats" , String( this.repeats ) );
		fill( "script-yes_words" , script.yes_words );
		fill( "script-heard_words" , script.heard_words );
		// The pauses alone: how long the words take depends on the voice.
		const seconds = script.lines.reduce( ( sum , line ) => sum + line.wait_seconds , 0 ) * ( script.repeats + 1 );
		const minutes = Math.round( seconds / 60 );
		Dom.text( Dom.get( "script-after-help" ) , seconds < 90 ? Words.fill( "voice.script_tab.after_seconds" , { seconds: seconds } ) : Words.fill( "voice.script_tab.after_minutes" , { minutes: minutes } ) );
		Dom.get( "voice-backup" ).checked = script.backup;
	},
};
