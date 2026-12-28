// The live call on the Voice and answers screen: the provider and its key,
// the filter, this device's sound, and the recordings for a helper to mark.
const CallSettings = {
	choices: [
		[ "call-provider" , "provider" , [ "openai" , "gemini" ] , "call.providers." ],
		[ "call-filter" , "filter" , [ "gentle" , "calm" , "everything" ] , "call.filters." ],
	],
	marks: [ "yes" , "no" , "not_an_answer" ],
	// While the sound check runs: what it has counted, and its timer.
	check: null,

	init() {
		const button = ( value , text , press ) => Dom.el( "button" , { class: "btn btn-outline-primary" , text: text , attrs: { type: "button" , "data-value": value } , on: { click: press } } );
		this.choices.forEach( ( [ id , field , values , key ] ) => {
			Dom.get( id ).replaceChildren( ...values.map( ( value ) => button( value , I18n.get( key + value ) , () => this.save( { [ field ]: value } ) ) ) );
		} );
		Dom.get( "call-device" ).replaceChildren( ...[ "headphones" , "speaker" ].map( ( value ) => button( value , I18n.get( "call.devices." + value ) , () => {
			CallSound.keep( { speaker: value === "speaker" } );
			this.stopCheck();
			this.render();
		} ) ) );
		Dom.get( "call-microphone" ).addEventListener( "change" , ( event ) => {
			CallSound.keep( { microphone: event.target.value } );
			this.stopCheck();
		} );
		Dom.get( "call-keep" ).addEventListener( "change" , ( event ) => this.save( { keep_clips: event.target.checked } ) );
		Dom.get( "call-minutes" ).addEventListener( "change" , ( event ) => {
			const minutes = Math.round( Number( event.target.value ) );
			if ( minutes >= 5 && minutes <= 120 ) this.save( { max_minutes: minutes } );
			else this.render();
		} );
		CallVoices.init();
		[ "openai" , "gemini" ].forEach( ( provider ) => {
			Dom.onSubmit( Dom.get( "call-key-" + provider + "-form" ) , ( event ) => this.saveKey( event , provider ) );
			Dom.get( "call-key-" + provider + "-remove" ).addEventListener( "click" , () => this.removeKey( provider ) );
		} );
		Dom.get( "call-check" ).addEventListener( "click" , () => { if ( this.check ) this.stopCheck(); else this.startCheck(); } );
		window.addEventListener( "nav" , () => {
			if ( Nav.current() === "voice" ) this.refresh();
			else this.stopCheck();
		} );
		Changes.watch( "voice" , { screen: "voice" , refresh: () => this.loadClips() } );
	},

	async refresh() {
		await Call.load();
		await Promise.all( [ this.loadClips() , this.loadMicrophones() ] );
	},

	async save( change ) {
		try {
			Call.settings = await Api.setCalls( change );
		} catch ( error ) {
			App.showError( error.message );
		}
		await Call.load();
	},

	async saveKey( event , provider ) {
		event.preventDefault();
		const input = Dom.get( "call-key-" + provider );
		if ( !input.value.trim() ) return;
		try {
			const out = await Api.setCallKey( provider , input.value );
			input.value = "";
			// With a key the provider may tell of more voices.
			delete CallVoices.voices[ provider ];
			Dom.toast( I18n.get( out.checked ? "call.key_saved" : "call.key_unchecked" ) , "ok" );
		} catch ( error ) {
			App.showError( error.message );
		}
		await Call.load();
	},

	async removeKey( provider ) {
		if ( !await Dom.confirm( I18n.get( "call.key_remove_confirm" ) ) ) return;
		try {
			await Api.setCallKey( provider , "" );
			Dom.toast( I18n.get( "call.key_removed" ) , "ok" );
		} catch ( error ) {
			App.showError( error.message );
		}
		await Call.load();
	},

	render() {
		const settings = Call.settings;
		Dom.show( Dom.get( "call-card" ) , Boolean( settings ) );
		Dom.show( Dom.get( "call-none" ) , !settings );
		Dom.show( Dom.get( "call-clips-card" ) , Boolean( settings ) );
		if ( !settings ) return;
		this.choices.forEach( ( [ id , field ] ) => VoiceSettings.mark( id , settings[ field ] ) );
		VoiceSettings.mark( "call-device" , CallSound.speaker ? "speaker" : "headphones" );
		CallVoices.render();
		const isReady = settings.ready[ settings.provider ];
		Dom.text( Dom.get( "call-provider-help" ) , I18n.get( !isReady ? ( settings.may_set_keys ? "call.provider_no_key" : "call.provider_ask_owner" ) : settings.ready.openai ? "call.provider_ready" : "call.provider_no_judge" ) );
		Dom.text( Dom.get( "call-filter-help" ) , I18n.get( "call.filters_help." + settings.filter ) );
		Dom.get( "call-keep" ).checked = settings.keep_clips;
		if ( document.activeElement !== Dom.get( "call-minutes" ) ) Dom.get( "call-minutes" ).value = String( settings.max_minutes );
		Dom.show( Dom.get( "call-keys" ) , settings.may_set_keys );
		[ "openai" , "gemini" ].forEach( ( provider ) => {
			Dom.get( "call-key-" + provider ).placeholder = I18n.get( settings.ready[ provider ] ? "call.key_set" : "call.key_empty" );
			Dom.show( Dom.get( "call-key-" + provider + "-remove" ) , settings.ready[ provider ] );
		} );
		Dom.show( Dom.get( "call-unsupported" ) , !CallSound.supported() );
		// The microphone is one: a call has it first.
		Dom.get( "call-check" ).disabled = !CallSound.supported() || Call.state !== "off";
		Dom.text( Dom.get( "call-check" ) , I18n.get( this.check ? "call.check_stop" : "call.check" ) );
		Dom.show( Dom.get( "call-check-box" ) , Boolean( this.check ) );
	},

	// Browsers name the microphones only once the page has been allowed to use one.
	async loadMicrophones() {
		if ( !CallSound.supported() ) return;
		const devices = await navigator.mediaDevices.enumerateDevices();
		const named = devices.filter( ( device ) => device.kind === "audioinput" && device.label && device.deviceId && device.deviceId !== "default" );
		const option = ( value , text ) => Dom.el( "option" , { text: text , attrs: { value: value } } );
		const select = Dom.get( "call-microphone" );
		select.replaceChildren( option( "" , I18n.get( "call.microphone_usual" ) ) , ...named.map( ( device ) => option( device.deviceId , device.label ) ) );
		select.value = named.some( ( device ) => device.deviceId === CallSound.microphone ) ? CallSound.microphone : "";
	},

	async startCheck() {
		if ( this.check || Call.state !== "off" ) return;
		CallVoices.stop();
		const check = { count: 0 , repeats: 0 , timer: null };
		this.check = check;
		const count = () => Dom.text( Dom.get( "call-check-count" ) , Words.fill( "call.check_count" , { count: check.count , repeats: check.repeats } ) );
		try {
			await CallSound.open( Call.settings.filter , ( message ) => {
				if ( message.type !== "piece" ) return;
				check.count += 1;
				if ( message.repeat ) check.repeats += 1;
				count();
			} , () => this.stopCheck() );
		} catch ( error ) {
			if ( this.check === check ) {
				this.stopCheck();
				App.showError( I18n.get( "call.ended.microphone" ) );
			}
			return;
		}
		count();
		Dom.text( Dom.get( "call-check-name" ) , Words.fill( "call.check_name" , { name: CallSound.name() || I18n.get( "call.check_unknown" ) } ) );
		check.timer = window.setInterval( () => { Dom.get( "call-check-level" ).value = Math.min( 1 , CallSound.level( CallSound.meter ) * 6 ); } , 80 );
		this.render();
		this.loadMicrophones();
	},

	stopCheck() {
		if ( !this.check ) return;
		window.clearInterval( this.check.timer );
		this.check = null;
		// A call that has started in the meantime keeps its sound.
		if ( Call.state === "off" ) CallSound.close();
		this.render();
	},

	async loadClips() {
		if ( !Call.settings ) return;
		try {
			const out = await Api.callClips();
			Dom.text( Dom.get( "call-score" ) , out.score.marked ? Words.fill( "call.score" , { right: out.score.right , marked: out.score.marked } ) : "" );
			Dom.get( "call-clips" ).replaceChildren( ...( out.clips.length ? out.clips.map( ( clip ) => this.row( clip ) ) : [ Dom.el( "li" , { class: "text-body-secondary" , text: I18n.get( "call.clips_none" ) } ) ] ) );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	row( clip ) {
		const button = ( kind , text , press , attrs ) => Dom.el( "button" , { class: "btn btn-sm " + kind , text: text , attrs: Object.assign( { type: "button" } , attrs ) , on: { click: press } } );
		const line = ( ...parts ) => Dom.el( "div" , { class: "d-flex flex-wrap align-items-center gap-2" , children: parts } );
		return Dom.el( "li" , { class: "d-flex flex-column gap-1 border-bottom pb-2" , children: [
			line( Dom.el( "span" , { class: "text-body-secondary" , children: [ Dom.when( clip.at ) ] } ) , Dom.el( "span" , { text: Words.fill( "call.clip_after" , { question: clip.question } ) } ) ),
			line( Dom.el( "strong" , { text: Words.fill( "call.clip_heard" , { verdict: I18n.get( "call.verdict." + ( clip.verdict || "none" ) ) } ) } ) , ...( clip.heard ? [ Dom.el( "span" , { text: Words.fill( "call.clip_words" , { heard: clip.heard } ) } ) ] : [] ) ),
			Dom.el( "div" , { class: "d-flex flex-wrap align-items-center gap-1" , attrs: { role: "group" , "aria-label": I18n.get( "call.clip_mark" ) } , children: [
				button( "btn-outline-secondary" , I18n.get( "call.clip_play" ) , () => this.play( clip ) ),
				...this.marks.map( ( mark ) => button( clip.mark === mark ? "btn-primary" : "btn-outline-primary" , I18n.get( "call.verdict." + mark ) , () => this.mark( clip , mark ) , { "aria-pressed": String( clip.mark === mark ) , "data-write": "" } ) ),
				button( "btn-outline-danger" , I18n.get( "call.clip_delete" ) , () => this.remove( clip ) , { "data-write": "" } ),
			] } ),
		] } );
	},

	play( clip ) {
		const player = Dom.get( "call-clip-player" );
		Dom.show( player , true );
		player.src = Api.clipSound( clip.id );
		player.play().catch( () => { /* its own button plays it */ } );
	},

	async mark( clip , mark ) {
		await this.change( () => Api.markClip( clip.id , clip.mark === mark ? null : mark ) );
	},

	async remove( clip ) {
		if ( await Dom.confirm( I18n.get( "call.clip_delete_confirm" ) ) ) await this.change( () => Api.deleteClip( clip.id ) );
	},

	async change( work ) {
		try {
			await work();
		} catch ( error ) {
			App.showError( error.message );
		}
		await this.loadClips();
	},
};
