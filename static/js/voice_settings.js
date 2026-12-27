// The Yes or no play screen, for the player's assistants: the switches, the
// pace, and how today went. It is away from the table on purpose, so nothing
// here is ever near Yes and No.
const VoiceSettings = {
	steps: [ "less" , "normal" , "more" ],
	modes: [ "usual" , "more_time" , "one_ask" , "easy" ],
	notes: [ "means_yes" , "means_no" , "talk" , "cheer" , "avoid" , "other" ],
	may: [ "modes" , "pace" , "pause" , "undo" , "moves" , "tables" , "chat" ],
	// The notes as the server has them, so a refresh leaves alone what is being typed.
	saved: {},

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
		Dom.get( "voice-agent-copy" ).addEventListener( "click" , () => Dom.copy( Dom.get( "voice-agent-text" ) ) );
		Dom.get( "voice-mode" ).replaceChildren( ...this.modes.map( ( mode ) => Dom.el( "button" , {
			class: "btn btn-outline-primary" , text: I18n.get( "voice.modes." + mode ) , attrs: { type: "button" , "data-mode": mode } ,
			on: { click: () => this.run( () => Api.setVoiceMode( mode ) ) } ,
		} ) ) );
		Dom.get( "agent-may" ).replaceChildren( ...this.may.map( ( name ) => Dom.el( "div" , { class: "form-check form-switch" , children: [
			Dom.el( "input" , { class: "form-check-input" , attrs: { type: "checkbox" , role: "switch" , id: "agent-may-" + name } , on: { change: ( event ) => this.run( () => Api.setAgentInstructions( { [ "may_" + name ]: event.target.checked } ) ) } } ),
			Dom.el( "label" , { class: "form-check-label" , text: I18n.get( "voice.may." + name ) , attrs: { for: "agent-may-" + name } } ),
		] } ) ) );
		Dom.onSubmit( Dom.get( "agent-form" ) , ( event ) => this.saveNotes( event ) );
		Speech.onVoices = () => this.renderVoices();
		this.renderVoices();
		[ "speech" , "wait" , "asks" ].forEach( ( name ) => {
			Dom.get( "voice-" + name ).replaceChildren( ...this.steps.map( ( step ) => Dom.el( "button" , {
				class: "btn btn-outline-primary" , text: I18n.get( "voice.steps." + name + "_" + step ) , attrs: { type: "button" , "data-write": "" } ,
				on: { click: () => this.pace( { [ name ]: step } ) } ,
			} ) ) );
		} );
		Dom.show( Dom.get( "voice-settings-panel" ) , true );
		window.addEventListener( "nav" , () => { if ( Nav.current() === "voice" ) this.refresh(); } );
		Changes.watch( "voice" , { screen: "voice" , refresh: () => this.refresh() } );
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

	async saveNotes( event ) {
		event.preventDefault();
		const notes = Object.fromEntries( this.notes.map( ( name ) => [ name , Dom.get( "agent-" + name ).value.trim() ] ) );
		try {
			this.renderAgent( await Api.setAgentInstructions( notes ) , true );
			Dom.toast( I18n.get( "ui.saved" ) , "ok" );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	renderAgent( out , all ) {
		this.notes.forEach( ( name ) => {
			const field = Dom.get( "agent-" + name );
			if ( all || field.value === ( this.saved[ name ] || "" ) ) field.value = out.notes[ name ];
		} );
		this.saved = out.notes;
		this.may.forEach( ( name ) => { Dom.get( "agent-may-" + name ).checked = out.may[ name ]; } );
		Dom.text( Dom.get( "voice-agent-guide" ) , out.guide );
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
			await Voice.load();
			const [ today , agent ] = await Promise.all( [ Api.voiceDay() , Api.agentInstructions() ] );
			this.renderDay( today.day );
			this.renderAgent( agent );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	seconds( ms ) { return ms == null ? "–" : Words.fill( "voice.seconds" , { count: ( ms / 1000 ).toFixed( 1 ) } ); },

	render() {
		const settings = Voice.settings;
		if ( !settings ) return;
		Dom.get( "voice-on" ).checked = settings.on;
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
		Dom.text( Dom.get( "voice-asks-now" ) , I18n.get( settings.pace.asks === 1 ? "voice.asks_one" : "voice.asks_two" ) );
	},

	renderDay( day ) {
		const rows = [ [ "questions" , day.questions ] , [ "yes" , day.yes ] , [ "no" , day.no ] , [ "silences" , day.silences ] , [ "late" , day.late ] , [ "by_assistant" , day.by_assistant ] , [ "usual" , this.seconds( day.usual_answer_ms ) ] , [ "longest" , this.seconds( day.longest_answer_ms ) ] ];
		Dom.get( "voice-day" ).replaceChildren( ...rows.map( ( [ name , value ] ) => Dom.el( "div" , { class: "d-flex justify-content-between gap-3 py-1 border-bottom" , children: [
			Dom.el( "dt" , { class: "fw-normal" , text: I18n.get( "voice.day." + name ) } ),
			Dom.el( "dd" , { class: "mb-0 fw-semibold" , text: String( value ) } ),
		] } ) ) );
	},
};
