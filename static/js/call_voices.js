// How the voice of a live call sounds, on the Voice and answers screen: which
// voice, what else its provider lets us pick, and a short call to hear it.
const CallVoices = {
	// Each option of a provider: the field, its values, and their words in the language file.
	options: {
		openai: [ [ "eagerness" , [ "low" , "medium" , "high" ] ] ],
		gemini: [ [ "waits" , [ true , false ] ] , [ "thinking" , [ "low" , "medium" , "high" ] ] , [ "language" , [ "en-US" , "en-GB" , "en-AU" , "en-IN" ] ] ],
	},
	// The voices of each provider, once they are known.
	voices: {},
	loading: "",
	// The provider whose list was cut short.
	short: "",
	// Whether voices made for other languages are listed too, until the page is loaded again.
	isAll: false,
	shown: "",
	sample: null,

	// A sample ends after this long, or when the voice has been quiet for a moment.
	sampleMs: 25000,
	quietMs: 1500,

	init() {
		Dom.get( "call-voice" ).addEventListener( "change" , ( event ) => this.save( "voice" , event.target.value ) );
		Dom.get( "call-voice-all" ).addEventListener( "change" , ( event ) => {
			this.isAll = event.target.checked;
			this.render();
		} );
		Object.entries( this.options ).forEach( ( [ provider , options ] ) => {
			Dom.get( "call-options-" + provider ).replaceChildren( ...options.map( ( [ field , values ] ) => this.row( provider , field , values ) ) );
		} );
		Dom.get( "call-try" ).addEventListener( "click" , () => { if ( this.sample ) this.stop(); else this.start(); } );
		window.addEventListener( "nav" , () => {
			if ( Nav.current() === "voice" ) return;
			this.stop();
			if ( this.short ) delete this.voices[ this.short ];
			this.short = "";
		} );
		window.addEventListener( "pagehide" , () => this.stop() );
	},

	row( provider , field , values ) {
		const id = "call-" + provider + "-" + field;
		const words = "call." + provider + "." + field;
		const button = ( value ) => Dom.el( "button" , { class: "btn btn-outline-primary" , text: I18n.get( words + "." + value ) , attrs: { type: "button" , "data-value": String( value ) } , on: { click: () => this.save( field , value ) } } );
		return Dom.el( "div" , { children: [
			Dom.el( "div" , { class: "voice-pace" , children: [
				Dom.el( "span" , { text: I18n.get( words + ".label" ) , attrs: { id: id + "-label" } } ),
				Dom.el( "div" , { class: "d-flex flex-wrap gap-1" , attrs: { id: id , role: "group" , "aria-labelledby": id + "-label" , "aria-describedby": id + "-help" , "data-write": "" } , children: values.map( button ) } ),
			] } ),
			Dom.el( "div" , { class: "form-text" , text: I18n.get( words + ".help" ) , attrs: { id: id + "-help" } } ),
		] } );
	},

	// The provider gets all of its options each time.
	async save( field , value ) {
		const provider = Call.settings.provider;
		this.stop();
		await CallSettings.save( { [ provider ]: Object.assign( {} , Call.settings[ provider ] , { [ field ]: value } ) } );
	},

	render() {
		const settings = Call.settings;
		if ( !settings ) return;
		const provider = settings.provider;
		Object.entries( this.options ).forEach( ( [ name , options ] ) => {
			Dom.show( Dom.get( "call-options-" + name ) , name === provider );
			options.forEach( ( [ field ] ) => VoiceSettings.mark( "call-" + name + "-" + field , String( settings[ name ][ field ] ) ) );
		} );
		this.renderVoices( provider , settings[ provider ].voice );
		const tries = Dom.get( "call-try" );
		tries.disabled = !settings.ready[ provider ] || !window.RTCPeerConnection || Call.state !== "off";
		Dom.text( tries , I18n.get( this.sample ? "call.try_stop" : "call.try" ) );
		if ( Nav.current() === "voice" ) this.load( provider );
	},

	renderVoices( provider , picked ) {
		const voices = this.voices[ provider ] || [];
		const select = Dom.get( "call-voice" );
		const isEnglish = ( voice ) => !voice.language || voice.language === "English";
		Dom.show( Dom.get( "call-voice-all-box" ) , !voices.every( isEnglish ) );
		// The picked voice is always there. A list somebody has open is not built again without need.
		const listed = voices.filter( ( voice ) => this.isAll || isEnglish( voice ) || voice.id === picked );
		const shown = provider + " " + listed.map( ( voice ) => voice.id ).join();
		if ( this.shown !== shown ) {
			select.replaceChildren( ...this.groups( listed ) );
			this.shown = shown;
		}
		if ( ![ ...select.options ].some( ( option ) => option.value === picked ) ) select.prepend( Dom.el( "option" , { text: picked , attrs: { value: picked } } ) );
		select.value = picked;
	},

	// The ones the provider puts first, then by language and accent, in the order they come.
	groups( voices ) {
		const groups = new Map();
		voices.forEach( ( voice ) => {
			const label = voice.featured ? I18n.get( "call.voice_featured" ) : voice.accent ? Words.fill( "call.voice_group" , { language: voice.language , accent: voice.accent } ) : voice.language;
			if ( !groups.has( label ) ) groups.set( label , [] );
			groups.get( label ).push( voice );
		} );
		return [ ...groups ].map( ( [ label , list ] ) => Dom.el( "optgroup" , { attrs: { label: label } , children: list.map( ( voice ) => Dom.el( "option" , { text: this.describe( voice ) , attrs: { value: voice.id } } ) ) } ) );
	},

	describe( voice ) {
		const gender = [ "female" , "male" , "neutral" ].includes( voice.gender ) ? I18n.get( "call.voice_gender." + voice.gender ) : "";
		const about = [ gender , voice.about ].filter( Boolean ).join( ", " );
		return about ? Words.fill( "call.voice_about" , { name: voice.name , about: about } ) : voice.name;
	},

	// Once for each provider. A list that was cut short is asked for again on the next visit.
	async load( provider ) {
		if ( this.voices[ provider ] || this.loading === provider ) return;
		this.loading = provider;
		try {
			const out = await Api.callVoices( provider );
			this.voices[ provider ] = out.voices;
			this.short = out.complete ? "" : provider;
		} catch ( error ) {
			App.showError( error.message );
			return;
		} finally {
			if ( this.loading === provider ) this.loading = "";
		}
		this.render();
	},

	// ---------------------------------------------------------------- the sample

	// A call of one line. The providers' files talk to this object as they do to Call.
	async start() {
		if ( this.sample || Call.state !== "off" ) return;
		CallSettings.stopCheck();
		const context = new AudioContext();
		context.resume();
		const line = new RTCPeerConnection();
		const provider = Call.settings.provider === "gemini" ? CallGemini : CallOpenAi;
		const channel = line.createDataChannel( provider.channel );
		const sample = { context: context , line: line , provider: provider , timers: [] , level: null , heardAt: 0 };
		const isGone = () => this.sample !== sample;
		const failed = ( message ) => {
			if ( isGone() ) return;
			this.stop();
			App.showError( message || I18n.get( "call.try_failed" ) );
		};
		this.sample = sample;
		this.render();
		sample.call = {
			ready: () => provider.say( I18n.get( "call.try_line" ) ),
			words() { /* nobody speaks but the voice */ },
			voice() { /* its sound is enough */ },
			end: () => failed(),
			send( event ) {
				if ( channel.readyState !== "open" ) return false;
				channel.send( JSON.stringify( event ) );
				return true;
			},
		};
		provider.open( sample.call );
		channel.addEventListener( "message" , ( event ) => {
			if ( isGone() ) return;
			let news;
			try { news = JSON.parse( typeof event.data === "string" ? event.data : new TextDecoder().decode( event.data ) ); } catch ( error ) { return; }
			// What went wrong, in the provider's words, is more use than our own guess.
			if ( news.type === "error" || news.event_type === "error" ) failed( news.error && news.error.message );
			else provider.receive( news );
		} );
		channel.addEventListener( "open" , () => { if ( !isGone() && provider === CallGemini ) sample.call.ready(); } );
		// The microphone stays off, so the voice hears silence. It has to be sent all
		// the same: without a source the browser sends nothing, and the voice waits
		// for sound before it says a word.
		const silence = context.createMediaStreamDestination();
		const source = context.createConstantSource();
		source.offset.value = 0;
		source.connect( silence );
		source.start();
		line.addTrack( silence.stream.getAudioTracks()[ 0 ] , silence.stream );
		line.addEventListener( "track" , ( event ) => { if ( !isGone() ) this.listen( sample , event.streams[ 0 ] || new MediaStream( [ event.track ] ) ); } );
		sample.timers.push( window.setTimeout( () => { if ( sample.heardAt ) this.stop(); else failed(); } , this.sampleMs ) );
		try {
			await line.setLocalDescription( await line.createOffer() );
			await Call.gathered( line );
			if ( isGone() ) return;
			const out = await Api.tryCallVoice( line.localDescription.sdp );
			if ( isGone() ) return;
			if ( out.usual_voice ) Dom.toast( I18n.get( "call.usual_voice" ) , "error" );
			await line.setRemoteDescription( { type: "answer" , sdp: out.sdp } );
		} catch ( error ) {
			failed( error.status ? error.message : "" );
		}
	},

	// Plays it by way of the sound that the press has started: iPads play nothing else.
	listen( sample , stream ) {
		sample.audio = new Audio();
		sample.audio.muted = true;
		sample.audio.srcObject = stream;
		sample.audio.play().catch( () => { /* only Chrome needs it, and it plays there */ } );
		sample.level = sample.context.createAnalyser();
		const source = sample.context.createMediaStreamSource( stream );
		source.connect( sample.level );
		source.connect( sample.context.destination );
		sample.timers.push( window.setInterval( () => {
			if ( CallSound.level( sample.level ) > 0.004 ) sample.heardAt = Date.now();
			else if ( sample.heardAt && Date.now() - sample.heardAt > this.quietMs ) this.stop();
		} , 100 ) );
	},

	stop() {
		const sample = this.sample;
		if ( !sample ) return;
		this.sample = null;
		// Clears a timeout and an interval alike.
		sample.timers.forEach( ( timer ) => window.clearInterval( timer ) );
		if ( sample.provider.call === sample.call ) sample.provider.close();
		if ( sample.audio ) sample.audio.srcObject = null;
		sample.line.close();
		sample.context.close().catch( () => { /* closed already */ } );
		this.render();
	},
};
