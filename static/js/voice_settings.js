// The Yes or no play screen, for the player's assistants: the switches, the
// pace, and how today went. It is away from the table on purpose, so nothing
// here is ever near Yes and No.
const VoiceSettings = {
	steps: [ "less" , "normal" , "more" ],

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
		Dom.get( "voice-agent-copy" ).addEventListener( "click" , () => this.copyAgent() );
		Speech.onVoices = () => this.renderVoices();
		this.renderVoices();
		[ "speech" , "wait" , "asks" ].forEach( ( name ) => {
			Dom.get( "voice-" + name ).replaceChildren( ...this.steps.map( ( step ) => Dom.el( "button" , {
				class: "btn btn-outline-primary" , text: I18n.get( "voice.steps." + name + "_" + step ) , attrs: { type: "button" , "data-write": "" } ,
				on: { click: () => this.pace( { [ name ]: step } ) } ,
			} ) ) );
		} );
		Dom.show( Dom.get( "voice-settings-panel" ) , true );
		window.addEventListener( "nav" , () => { if ( Nav.current() === "voice" ) this.open(); } );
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

	open() {
		this.refresh();
		this.loadAgent();
	},

	// Loaded before the press: Safari copies only inside the press itself.
	async loadAgent() {
		const text = Dom.get( "voice-agent-text" );
		if ( text.textContent !== "" ) return;
		try {
			const response = await fetch( "/voice-agent.md" , { credentials: "same-origin" } );
			if ( !response.ok ) throw new Error( String( response.status ) );
			text.textContent = await response.text();
			Dom.get( "voice-agent-copy" ).disabled = false;
		} catch ( error ) {
			App.showError( I18n.get( "voice.agent_failed" ) );
		}
	},

	async copyAgent() {
		// Over plain http Dom.copy selects the text instead, so it has to be in sight.
		if ( !navigator.clipboard ) Dom.get( "voice-agent-details" ).open = true;
		await Dom.copy( Dom.get( "voice-agent-text" ) );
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
			this.renderDay( ( await Api.voiceDay() ).day );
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
