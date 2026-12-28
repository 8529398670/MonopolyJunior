// The Silence tab of the Voice and answers screen: what the game does while
// nobody answers, the helpers' own instructions for it, and what it did today.
// Every choice saves at once; only the instructions have a button.
const SilenceSettings = {
	presets: [ "patient" , "normal" , "moving" , "own" ],
	does: [ "other_words" , "again" , "cheer" , "check_in" , "note" ],
	after: [ "keep_asking" , "play_on" , "pause" ],
	// The number boxes, each with its field in the plan.
	numbers: { "silence-repeat": "repeat_seconds" , "silence-long": "long_minutes" , "silence-long-every": "long_every_seconds" , "silence-hold": "hold_seconds" },
	most: 8,
	// The instructions as the server has them, so a refresh leaves alone what is being typed.
	saved: "",

	init() {
		const group = ( id , values , key , save ) => Dom.get( id ).replaceChildren( ...values.map( ( value ) => Dom.el( "button" , {
			class: "btn btn-outline-primary" , text: I18n.get( key + value ) , attrs: { type: "button" , "data-value": value } , on: { click: () => save( value ) } ,
		} ) ) );
		group( "silence-preset" , this.presets , "voice.silence.preset_" , ( value ) => { if ( value !== "own" ) this.save( { preset: value } ); } );
		group( "silence-after" , this.after , "voice.silence.after_" , ( value ) => this.save( { long_does: value } ) );
		Object.entries( this.numbers ).forEach( ( [ id , field ] ) => {
			const input = Dom.get( id );
			input.addEventListener( "change" , () => {
				const number = Math.round( Number( input.value ) );
				if ( input.value !== "" && number >= Number( input.min ) && number <= Number( input.max ) ) this.save( { [ field ]: number } );
				else this.render( true );
			} );
		} );
		Dom.get( "silence-backup" ).addEventListener( "change" , ( event ) => this.save( { backup: event.target.checked } ) );
		Dom.get( "silence-add" ).addEventListener( "click" , () => this.saveSteps( this.read().concat( { after_seconds: 20 , does: "check_in" , words: "" } ) ) );
		Dom.get( "silence-open" ).addEventListener( "click" , () => VoiceSettings.run( () => Api.setVoiceMode( "no_limit" ) ) );
		Dom.onSubmit( Dom.get( "silence-form" ) , ( event ) => this.saveNote( event ) );
	},

	async save( change ) {
		try {
			await Api.setSilence( change );
		} catch ( error ) {
			App.showError( error.message );
			this.render( true );
		}
		await VoiceSettings.refresh();
	},

	// The steps as they stand on the screen.
	read() {
		return Dom.all( "li" , Dom.get( "silence-steps" ) ).map( ( row ) => {
			const [ after , does , words ] = [ "after" , "does" , "words" ].map( ( name ) => row.querySelector( '[data-part="' + name + '"]' ).value.trim() );
			return { after_seconds: after === "" ? null : Math.round( Number( after ) ) , does: does , words: words };
		} );
	},

	saveSteps( steps ) {
		// Moving or removing a row has to show at once.
		if ( document.activeElement && !document.activeElement.matches( "input , select" ) ) document.activeElement.blur();
		return this.save( { steps: steps } );
	},

	row( step , at , count ) {
		const name = ( key ) => Words.fill( "voice.silence." + key , { number: at + 1 } );
		const changed = { change: () => this.saveSteps( this.read() ) };
		const button = ( icon , key , disabled , work ) => {
			const made = Dom.el( "button" , { class: "btn btn-outline-secondary" , attrs: { type: "button" , "aria-label": name( key ) , title: name( key ) } , on: { click: () => this.saveSteps( work( this.read() ) ) } , children: [ Dom.el( "i" , { class: "bi " + icon , attrs: { "aria-hidden": "true" } } ) ] } );
			made.disabled = disabled;
			return made;
		};
		const swap = ( steps , one , other ) => {
			[ steps[ one ] , steps[ other ] ] = [ steps[ other ] , steps[ one ] ];
			return steps;
		};
		const does = Dom.el( "select" , { class: "form-select" , attrs: { "data-part": "does" , "aria-label": name( "step_does" ) } , on: changed , children: this.does.map( ( value ) => Dom.el( "option" , { text: I18n.get( "voice.silence.does_" + value ) , attrs: { value: value } } ) ) } );
		does.value = step.does;
		const words = Dom.el( "input" , { class: "form-control" , attrs: { type: "text" , maxlength: "160" , value: step.words , "data-part": "words" , "aria-label": name( "step_words" ) , placeholder: I18n.get( "voice.silence.words_example" ) } , on: changed } );
		words.disabled = step.does === "note";
		return Dom.el( "li" , { class: "silence-step" , children: [
			Dom.el( "div" , { class: "input-group silence-after" , children: [
				Dom.el( "span" , { class: "input-group-text" , text: I18n.get( "voice.silence.step_after_short" ) } ),
				Dom.el( "input" , { class: "form-control" , attrs: { type: "number" , min: "3" , max: "300" , step: "1" , inputmode: "numeric" , value: step.after_seconds == null ? "" : String( step.after_seconds ) , placeholder: I18n.get( "voice.silence.usual" ) , "data-part": "after" , "aria-label": name( "step_after" ) } , on: changed } ),
				Dom.el( "span" , { class: "input-group-text" , text: I18n.get( "voice.silence.seconds_short" ) } ),
			] } ),
			does,
			words,
			Dom.el( "div" , { class: "btn-group" , children: [
				button( "bi-arrow-up" , "step_up" , at === 0 , ( steps ) => swap( steps , at , at - 1 ) ),
				button( "bi-arrow-down" , "step_down" , at === count - 1 , ( steps ) => swap( steps , at , at + 1 ) ),
				button( "bi-x-lg" , "step_remove" , count === 1 , ( steps ) => steps.filter( ( one , each ) => each !== at ) ),
			] } ),
		] } );
	},

	render( force ) {
		const settings = Voice.settings;
		const plan = settings && settings.silence;
		if ( !plan ) return;
		VoiceSettings.mark( "silence-preset" , plan.preset );
		Dom.show( Dom.get( "silence-preset" ).querySelector( '[data-value="own"]' ) , plan.preset === "own" );
		Dom.text( Dom.get( "silence-preset-help" ) , I18n.get( "voice.silence.preset_help." + plan.preset ) );
		VoiceSettings.mark( "silence-after" , plan.long_does );
		Dom.text( Dom.get( "silence-after-help" ) , I18n.get( "voice.silence.after_help." + plan.long_does ) );
		const focused = document.activeElement;
		Object.entries( this.numbers ).forEach( ( [ id , field ] ) => { if ( force || focused !== Dom.get( id ) ) Dom.get( id ).value = String( plan[ field ] ); } );
		Dom.get( "silence-backup" ).checked = plan.backup;
		// A row that is being typed in is left alone.
		const list = Dom.get( "silence-steps" );
		const isBusy = list.contains( focused ) && focused.matches( "input , select" ) && list.children.length === plan.steps.length;
		if ( force || !isBusy ) list.replaceChildren( ...plan.steps.map( ( step , at ) => this.row( step , at , plan.steps.length ) ) );
		Dom.get( "silence-add" ).disabled = plan.steps.length >= this.most;
		const isOpen = settings.pace.mode === "no_limit";
		Dom.show( Dom.get( "silence-limit" ) , !isOpen );
		if ( !isOpen ) Dom.text( Dom.get( "silence-limit-text" ) , Words.fill( "voice.silence.limit" , { mode: I18n.get( "voice.modes." + settings.pace.mode ) , asks: settings.pace.asks } ) );
	},

	renderNote( notes ) {
		const field = Dom.get( "agent-quiet" );
		if ( field.value === this.saved ) field.value = notes.quiet;
		this.saved = notes.quiet;
	},

	async saveNote( event ) {
		event.preventDefault();
		try {
			const out = await Api.setAgentInstructions( { quiet: Dom.get( "agent-quiet" ).value.trim() } );
			Dom.get( "agent-quiet" ).value = this.saved = out.notes.quiet;
			Dom.toast( I18n.get( "ui.saved" ) , "ok" );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	renderQuiet( rows ) {
		Dom.show( Dom.get( "silence-none" ) , rows.length === 0 );
		Dom.get( "silence-happened" ).replaceChildren( ...rows.slice().reverse().map( ( one ) => Dom.el( "li" , { class: "d-flex flex-wrap gap-2" , children: [
			Dom.el( "span" , { class: "text-body-secondary" , children: [ Dom.when( one.at ) ] } ),
			Dom.el( "span" , { text: I18n.get( "voice.heard.kind." + one.kind ) } ),
			Dom.el( "strong" , { text: Words.fill( one.event === "asked" ? "voice.silence.did_" + ( one.does || "again" ) : "voice.silence.event_" + one.event , { seconds: one.seconds } ) } ),
		] } ) ) );
	},
};
