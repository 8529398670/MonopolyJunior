// A live call at the table: a voice model speaks and listens in place of the
// browser's own voice. js/voice.js still runs the game: which question is open,
// how long to wait, and what silence does. A call only gives it another mouth
// (say, hush) and ears (Voice.hear), so when a call ends Voice goes on alone.
//
// The rules, which everything here follows:
//   1. An answer counts the first time. Nothing confirms it or asks for it again.
//   2. Unsure means that nobody says anything about it to the player. Repeated
//      words that were surely no answer may get an "I hear you" (Voice.repeated).
//   3. While there is sound that may be the player's, or a clip is being listened
//      to, the game does not ask and does not make its default move (holds). That
//      has a limit (Voice.listen): a noise must never end the asking.
//   4. The filter decides what may interrupt the voice, not what gets heard.
//   5. Silence is never a yes.
const Call = {
	state: "off",
	settings: null,
	line: null,
	channel: null,
	provider: null,
	remote: null,
	// Goes up with every start and end, so that late news of an old call is not taken for new.
	turn: 0,
	// Goes up to stop waiting for what is being said.
	saying: 0,
	misses: 0,
	voiceAt: 0,
	hasLevel: false,
	// The player's sound: whether there is some now, the burst it is in, and the one before.
	sound: false,
	burst: null,
	last: null,
	// The bursts being listened to.
	checking: new Set(),
	order: Promise.resolve(),
	// Until when a clip that may have been an answer keeps the game quiet.
	unsureUntil: 0,
	// The ask it was for: more of the same sound does not make it longer.
	unsureOf: 0,
	note: "",
	busyAt: 0,
	awayAt: 0,
	startedAt: 0,

	// The transcript comes a little after the sound.
	wordsMs: 700,
	unsureMs: 20000,
	// The voice has this long to begin, or the page's own voice says the line.
	beginMs: 5000,
	mostMisses: 3,
	// A line waits this long at most for a gap in the sound.
	gapMs: 3000,
	idleMs: 10 * 60 * 1000,
	awayMs: 2 * 60 * 1000,

	yes: [ "yes" , "yeah" , "yep" , "yup" , "yuh" , "yea" , "yah" , "uh-huh" , "mhm" , "mm-hmm" , "ok" , "okay" , "sure" ],
	no: [ "no" , "nope" , "nah" , "nuh" , "uh-uh" , "nuh-uh" ],

	async init() {
		CallSound.load();
		Dom.get( "call-toggle" ).addEventListener( "click" , () => { if ( this.state === "off" ) this.start(); else this.end( "" ); } );
		window.addEventListener( "pagehide" , () => this.end( "" ) );
		window.setInterval( () => this.tick() , 100 );
		Changes.watch( "voice" , { refresh: () => this.load() } );
		await this.load();
	},

	async load() {
		try {
			this.settings = await Api.calls();
		} catch ( error ) {
			// Somebody who only looks on has no calls.
			this.settings = null;
		}
		if ( this.settings ) CallSound.mode( this.settings.filter );
		CallSettings.render();
		this.render();
	},

	live() { return this.state === "on"; },

	possible() { return Boolean( Voice.settings && Voice.settings.talker === "call" && this.settings && this.settings.ready[ this.settings.provider ] && CallSound.supported() ); },

	// Whether the game has to leave the player in peace right now.
	holds() { return this.hasSound() || this.checks() || Date.now() < this.unsureUntil || ( this.live() && this.speaks() ); },

	// Whether there is sound that may be the player's. What began while the voice was
	// speaking may be its echo, and what was listened to and was no answer is none.
	hasSound() { return this.sound && !( this.burst && ( this.burst.isEcho || this.burst.isNothing ) ); },

	// Whether a clip is being listened to that the open question waits for.
	checks() { return [ ...this.checking ].some( ( burst ) => !burst.isSettled && !burst.isEcho && this.open( burst ) ); },

	// Waits for a moment to speak, for no longer than most.
	async quiet( gone , most ) {
		const end = Date.now() + most;
		while ( !gone() && this.holds() && Date.now() < end ) await Voice.wait( 100 );
	},

	// ------------------------------------------------------------------ the line

	async start() {
		if ( this.state !== "off" || !this.possible() || !Voice.active() ) return;
		const turn = ++this.turn;
		const gone = () => turn !== this.turn;
		const id = Table.game.id;
		this.state = "starting";
		this.note = "";
		Voice.standIn = false;
		Voice.hush();
		this.render();
		try {
			await CallSound.open( this.settings.filter , ( message ) => this.hears( message ) , () => this.end( "microphone" ) );
			if ( gone() ) return;
			this.provider = this.settings.provider === "gemini" ? CallGemini : CallOpenAi;
			this.provider.open( this );
			const line = new RTCPeerConnection();
			this.line = line;
			line.addTrack( CallSound.out.stream.getAudioTracks()[ 0 ] , CallSound.out.stream );
			line.addEventListener( "track" , ( event ) => this.listen( event.streams[ 0 ] || new MediaStream( [ event.track ] ) ) );
			line.addEventListener( "connectionstatechange" , () => this.lineChanged( line ) );
			this.channel = line.createDataChannel( this.provider.channel );
			this.channel.addEventListener( "message" , ( event ) => this.receive( event.data , turn ) );
			this.channel.addEventListener( "close" , () => { if ( !gone() ) this.end( "dropped" ); } );
			this.channel.addEventListener( "open" , () => { if ( !gone() && this.provider === CallGemini ) this.ready(); } );
			await line.setLocalDescription( await line.createOffer() );
			await this.gathered( line );
			if ( gone() ) return;
			const out = await Api.startCall( id , line.localDescription.sdp );
			if ( gone() ) return;
			if ( out.usual_voice ) Dom.toast( I18n.get( "call.usual_voice" ) , "error" );
			await line.setRemoteDescription( { type: "answer" , sdp: out.sdp } );
			window.setTimeout( () => { if ( !gone() && this.state === "starting" ) this.end( "failed" ); } , 12000 );
		} catch ( error ) {
			if ( gone() ) return;
			const denied = [ "NotAllowedError" , "NotFoundError" , "NotReadableError" ].includes( error.name );
			this.end( denied ? "microphone" : "failed" , error.status ? error.message : "" );
		}
	},

	// The addresses this browser can be reached at go along with the offer.
	gathered( line ) {
		if ( line.iceGatheringState === "complete" ) return Promise.resolve();
		return new Promise( ( resolve ) => {
			line.addEventListener( "icegatheringstatechange" , () => { if ( line.iceGatheringState === "complete" ) resolve(); } );
			window.setTimeout( resolve , 1500 );
		} );
	},

	lineChanged( line ) {
		if ( line !== this.line ) return;
		if ( line.connectionState === "failed" ) this.end( "dropped" );
		if ( line.connectionState === "disconnected" ) window.setTimeout( () => {
			if ( line === this.line && line.connectionState === "disconnected" ) this.end( "dropped" );
		} , 4000 );
	},

	listen( stream ) {
		const audio = Dom.get( "call-audio" );
		audio.srcObject = stream;
		audio.play().catch( () => { /* it plays with the next press */ } );
		if ( !CallSound.context ) return;
		this.remote = CallSound.context.createAnalyser();
		CallSound.context.createMediaStreamSource( stream ).connect( this.remote );
	},

	receive( data , turn ) {
		if ( turn !== this.turn ) return;
		let event;
		try { event = JSON.parse( typeof data === "string" ? data : new TextDecoder().decode( data ) ); } catch ( error ) { return; }
		this.provider.receive( event );
	},

	send( event ) {
		if ( !this.channel || this.channel.readyState !== "open" ) return false;
		this.channel.send( JSON.stringify( event ) );
		return true;
	},

	ready() {
		if ( this.state !== "starting" ) return;
		this.state = "on";
		this.misses = 0;
		this.startedAt = this.busyAt = Date.now();
		this.stayAwake();
		this.render();
		Voice.again();
	},

	async stayAwake() {
		try { this.awake = await navigator.wakeLock.request( "screen" ); } catch ( error ) { /* the screen may go dark */ }
	},

	// Ends the call. A reason means that nobody asked for it: then the page's own
	// voice goes on from the open question. A clip still being listened to counts
	// as before.
	end( reason , message ) {
		if ( this.state === "off" ) return;
		this.turn += 1;
		this.saying += 1;
		if ( this.provider ) this.provider.close();
		this.state = "off";
		if ( this.line ) this.line.close();
		CallSound.close();
		Dom.get( "call-audio" ).srcObject = null;
		if ( this.awake ) this.awake.release().catch( () => { /* released already */ } );
		this.line = this.channel = this.provider = this.remote = this.awake = null;
		this.sound = this.hasLevel = false;
		this.burst = this.last = null;
		this.voiceAt = 0;
		this.note = "";
		if ( reason ) {
			Voice.standIn = [ "dropped" , "failed" , "microphone" , "silent" , "long" ].includes( reason );
			Dom.toast( message || I18n.get( "call.ended." + reason ) , "error" );
		}
		this.render();
		Voice.again();
	},

	// Ten times a second: is the voice speaking, and has the call been forgotten?
	tick() {
		if ( !this.live() ) {
			// The helper's note about a long silence comes without a call too.
			if ( Voice.active() ) this.render();
			return;
		}
		const now = Date.now();
		if ( CallSound.level( this.remote ) > 0.004 ) {
			this.hasLevel = true;
			this.voiceAt = now;
		}
		// While a question is open the call stays, however quiet it is.
		if ( Voice.out && Voice.out.state === "ask" ) this.busyAt = now;
		if ( Voice.active() ) this.awayAt = 0;
		else if ( !this.awayAt ) this.awayAt = now;
		if ( now - this.startedAt > this.settings.max_minutes * 60000 ) this.end( "long" );
		else if ( now - this.busyAt > this.idleMs ) this.end( "idle" );
		else if ( this.awayAt && now - this.awayAt > this.awayMs ) this.end( "away" );
		else this.render();
	},

	// ----------------------------------------------------------------- the mouth

	speaks() { return Date.now() - this.voiceAt < 700; },

	// The voice's own words, as they come. Where its loudness cannot be read they
	// say how long it goes on.
	voice( text ) {
		if ( this.hasLevel ) return;
		const words = text.trim().split( /\s+/ ).filter( Boolean ).length;
		this.voiceAt = Math.max( Date.now() , this.voiceAt ) + words * 350;
	},

	async until( test , most , turn ) {
		const end = Date.now() + most;
		while ( Date.now() < end ) {
			if ( turn !== this.saying ) return false;
			if ( test() ) return true;
			await Voice.wait( 50 );
		}
		return false;
	},

	// Has the voice say a line, and resolves when it has. The page's own voice
	// says it when the other one does not begin.
	async say( text , rate ) {
		const turn = ++this.saying;
		const audio = Dom.get( "call-audio" );
		await this.until( () => !this.speaks() , 1500 , turn );
		if ( turn !== this.saying || !this.live() ) return;
		audio.muted = false;
		const isSent = this.provider.say( text );
		if ( isSent && await this.until( () => this.speaks() , this.beginMs , turn ) ) {
			this.misses = 0;
			await this.until( () => !this.speaks() , 20000 , turn );
			return;
		}
		if ( turn !== this.saying || !this.live() ) return;
		// It may still begin: nobody should hear the line twice.
		audio.muted = true;
		this.provider.hush();
		this.misses += 1;
		await Speech.say( text , rate );
		if ( this.misses >= this.mostMisses && turn === this.saying ) this.end( "silent" );
	},

	// Cuts off what is being said, at once.
	hush() {
		this.saying += 1;
		this.unsureUntil = 0;
		if ( !this.live() ) return;
		if ( this.speaks() ) {
			Dom.get( "call-audio" ).muted = true;
			this.provider.hush();
		}
	},

	// ------------------------------------------------------------------ the ears

	// What the filter tells about the player's sound.
	hears( message ) {
		const now = Date.now();
		if ( message.type === "sound" && message.on ) {
			this.busyAt = now;
			this.sound = true;
			this.burst = { began: now , words: "" , isOver: false , isSettled: false , repeats: 0 , isEcho: this.live() && this.speaks() , isNothing: false , asked: this.live() ? Voice.asked() : null };
		}
		if ( message.type === "sound" && !message.on ) this.sound = false;
		if ( message.type === "clip" && this.burst ) {
			const burst = this.burst;
			burst.repeats += message.repeats;
			if ( message.over ) {
				burst.isOver = true;
				burst.ended = now;
				this.last = burst;
				this.burst = null;
			}
			this.check( burst , message );
		}
		this.render();
	},

	// The question a burst may answer: the one that was being asked when it began.
	open( burst ) { return burst.asked && Voice.isOpen( burst.asked ) ? burst.asked : null; },

	// The player's words, as the provider writes them down. They come later than
	// the sound, so the first moment of a burst still brings the words before it.
	words( text ) {
		const now = Date.now();
		const isNew = this.burst && now - this.burst.began > 600;
		const burst = isNew ? this.burst : this.last && now - this.last.ended < 3000 ? this.last : this.burst;
		if ( !burst ) return;
		burst.words += text;
		this.understand( burst );
	},

	// The quick path: a clear word after the question. A yes counts at once. A no
	// has to stand alone, since a run of them is often no answer.
	understand( burst ) {
		const asked = this.open( burst );
		if ( burst.isSettled || !asked || !asked.ended || burst.began < asked.ended ) return;
		const words = this.split( burst.words );
		const own = this.own();
		const count = ( list ) => words.filter( ( word ) => list.includes( word ) ).length;
		const [ yes , no ] = [ count( own.yes ) , count( own.no ) ];
		if ( words.length - yes - no > 3 ) return;
		if ( yes > 0 && no === 0 ) this.settle( burst , asked , "yes" , "words" , burst.words );
		if ( no === 1 && yes === 0 && burst.isOver && burst.repeats === 0 ) this.settle( burst , asked , "no" , "words" , burst.words );
	},

	// Whether a burst is the player's repeated words, and not a noise in the room or
	// the echo of the voice.
	hasRepeats( burst , heard ) {
		const words = this.split( heard || burst.words );
		return !burst.isEcho && words.length > 0 && ( burst.repeats > 0 || new Set( words ).size < words.length );
	},

	split( text ) { return text.toLowerCase().replace( /[’']/g , "'" ).split( /[^\p{L}\p{N}'-]+/u ).filter( Boolean ); },

	// The words for yes and no, with the single words of the helpers' notes.
	own() {
		const notes = Voice.settings && Voice.settings.notes;
		const from = ( note ) => String( note || "" ).split( /[,;\n]/ ).map( ( part ) => part.toLowerCase().replace( /["“”.!?]/g , "" ).trim() ).filter( ( part ) => part && !/\s/.test( part ) );
		const [ yes , no ] = notes ? [ from( notes.means_yes ) , from( notes.means_no ) ] : [ [] , [] ];
		return {
			yes: this.yes.filter( ( word ) => !no.includes( word ) ).concat( yes ),
			no: this.no.filter( ( word ) => !yes.includes( word ) ).concat( no ),
		};
	},

	settle( burst , asked , answer , how , heard ) {
		burst.isSettled = true;
		this.unsureUntil = 0;
		this.note = "";
		Voice.hear( answer , asked , { how: how , heard: heard.trim().slice( 0 , 300 ) , ms: Math.max( 0 , burst.began - ( asked.latest && asked.latest <= burst.began ? asked.latest : asked.ended || burst.began ) ) } );
	},

	// The other path: all of the sound goes to a model that listens for an answer
	// in it. The game holds still meanwhile, and clips are taken in their order.
	check( burst , message ) {
		if ( burst.isSettled || !this.open( burst ) ) return;
		this.checking.add( burst );
		burst.clips = ( burst.clips || 0 ) + 1;
		const asked = burst.asked;
		const isEarly = !asked.ended || burst.began < asked.ended;
		const listening = this.listenTo( burst , message , asked , isEarly );
		this.order = this.order.then( async () => {
			const out = await listening;
			burst.clips -= 1;
			if ( burst.clips === 0 ) this.checking.delete( burst );
			if ( out && !burst.isSettled && this.open( burst ) ) {
				if ( out.verdict === "yes" || out.verdict === "no" ) this.settle( burst , asked , out.verdict , "hidden" , out.heard || burst.words );
				burst.isNothing = out.verdict === "not_an_answer";
				if ( burst.isNothing && burst.isOver && this.hasRepeats( burst , out.heard ) ) Voice.repeated( burst );
				if ( out.verdict === "unsure" ) {
					if ( this.unsureOf !== asked.latest ) this.unsureUntil = Date.now() + this.unsureMs;
					this.unsureOf = asked.latest;
					asked.isRepeated = false;
					this.note = I18n.get( "call.maybe" );
				}
			}
			this.render();
		} );
	},

	async listenTo( burst , message , asked , isEarly ) {
		try {
			if ( message.over ) {
				await Voice.wait( this.wordsMs );
				this.understand( burst );
			}
			if ( burst.isSettled || !this.open( burst ) ) return null;
			return await Api.hearClip( asked.game , { version: asked.version , move: asked.move , early: isEarly } , CallSound.wav( message.samples , message.rate ) );
		} catch ( error ) {
			// Nobody could listen. The buttons still work.
			return null;
		}
	},

	// ---------------------------------------------------------------- the button

	render() {
		const on = this.state !== "off";
		const button = Dom.get( "call-toggle" );
		Dom.show( Dom.get( "call-bar" ) , on || Voice.active() );
		Dom.show( button , on || this.possible() );
		button.classList.toggle( "btn-danger" , on );
		button.classList.toggle( "btn-light" , !on );
		const label = I18n.get( on ? "call.stop" : "call.start" );
		if ( Dom.get( "call-label" ).textContent !== label ) Dom.text( Dom.get( "call-label" ) , label );
		if ( Date.now() > this.unsureUntil ) this.note = "";
		// Only what a helper can act on: a text for every sound would flash all the time.
		const status = this.state === "starting" ? I18n.get( "call.starting" ) : this.note || Voice.longNote() || Voice.note || Voice.absent();
		if ( Dom.get( "call-status" ).textContent !== status ) Dom.text( Dom.get( "call-status" ) , status );
	},
};
