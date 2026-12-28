// Yes or no play at the table: one question at a time, out loud and with two
// large buttons. After silence it asks once more, then has the game make its
// default move, and goes on.
//
// The server has the questions, their words and the pace. This file asks them
// and keeps the time. Only a page with "Ask out loud on this device" on does
// that, and only one at a time (Api.speaking); any other page shows the
// buttons and waits.
const Voice = {
	me: null,
	settings: null,
	key: "park.voice",
	page: Math.random().toString( 36 ).slice( 2 ),
	// Whether this browser asks out loud.
	aloud: false,
	speaks: false,
	// A live call has ended by itself: this page speaks in its place.
	standIn: false,
	// Goes up to stop whatever is being asked.
	run: 0,
	// The table's id, version and rev last looked at, and the question they gave.
	seen: "",
	signature: "",
	out: null,
	// The last version whose events were said.
	heard: null,
	heardAt: null,
	askedAt: 0,
	// When the open question was first asked, from its first word to its last, and
	// when its latest ask ended.
	asking: null,
	// Whether the question asked last had "say yes" in it.
	prompted: false,
	sending: false,
	// The question the game has just answered by itself, while its buttons stay.
	late: null,
	lateMs: 8000,
	renewMs: 8000,
	// Between two sentences, in simple speech.
	pauseMs: 600,
	// With no time limit the quiet between two asks grows up to this.
	quietMs: 60000,
	// Everything said goes one after the other.
	saying: Promise.resolve(),

	async init( me ) {
		this.me = me;
		try { this.aloud = window.localStorage.getItem( this.key ) === "on"; } catch ( error ) { /* no storage: off */ }
		Speech.init( () => this.again() );
		Dom.get( "voice-yes" ).addEventListener( "click" , () => this.press( "yes" ) );
		Dom.get( "voice-no" ).addEventListener( "click" , () => this.press( "no" ) );
		const settled = Table.onSettled;
		Table.onSettled = () => {
			if ( settled ) settled();
			this.update();
		};
		document.addEventListener( "visibilitychange" , () => this.again() );
		window.addEventListener( "nav" , () => this.again() );
		window.addEventListener( "pagehide" , () => this.release() );
		window.setInterval( () => this.renew() , this.renewMs );
		Changes.watch( "voice" , { refresh: () => this.load() } );
		await this.load();
	},

	async load() {
		const was = this.settings;
		this.settings = await Api.voice();
		VoiceSettings.render();
		if ( !was || was.on !== this.settings.on || this.asksRoll( was ) !== this.asksRoll( this.settings ) ) this.again();
	},

	asksRoll( settings ) { return settings.ask_roll && settings.pace.mode !== "easy"; },

	setAloud( on ) {
		this.aloud = on;
		this.standIn = false;
		try { window.localStorage.setItem( this.key , on ? "on" : "off" ); } catch ( error ) { /* this visit only */ }
		this.again();
	},

	active() {
		return Boolean( this.settings && this.settings.on && Nav.current() === "play" && !document.hidden && !Table.replaying
			&& Table.game && Table.live && Table.live.you != null && Table.game.status !== "lobby" );
	},

	// Whether the buttons stand in for Roll and the other choices.
	shows() { return this.active() && Boolean( this.late || ( this.out && this.out.state === "ask" ) ); },

	// Looks again from the start: a setting changed, or the page came back.
	again() {
		this.seen = this.signature = "";
		this.update();
	},

	// Cuts off whatever is being said.
	hush() {
		Speech.stop();
		Call.hush();
	},

	stop() {
		this.run += 1;
		this.out = this.late = null;
		this.seen = this.signature = "";
		this.heard = null;
		this.hush();
		this.release();
		this.render();
	},

	// The table may have changed. Called when the board has caught up, and with
	// every table from the server: a no changes the question and not the board.
	async update() {
		if ( !this.active() ) {
			if ( this.out || this.speaks ) this.stop();
			return;
		}
		if ( this.sending ) return;
		const game = Table.game;
		if ( this.answered( game ) ) this.withdraw();
		if ( Table.running ) return;
		if ( this.heardAt !== game.id ) {
			this.heard = this.out = this.late = null;
			this.standIn = false;
			this.heardAt = game.id;
		}
		const seen = [ game.id , Table.live.version , game.rev ].join( "|" );
		if ( seen === this.seen ) return;
		this.seen = seen;
		let out;
		try {
			// Far behind, only the latest is worth hearing.
			out = await Api.questions( game.id , this.heard == null ? undefined : Math.max( this.heard , Table.live.version - 3 ) );
		} catch ( error ) {
			if ( seen === this.seen ) this.seen = "";
			return;
		}
		if ( seen !== this.seen || !this.active() ) return;
		if ( out.version !== Table.live.version ) {
			// It has moved on since. The nudge about it may have been lost, so the
			// newer table is fetched rather than waited for.
			this.seen = "";
			if ( out.version > Table.live.version ) Play.load();
			return;
		}
		if ( this.late && !out.late_move ) {
			// The late answer has come from somewhere else, or is of no use now.
			this.late = null;
			this.render();
		}
		const signature = [ game.id , out.version , out.state , out.questions.length ? out.questions[ 0 ].move + out.questions[ 0 ].ask : "" , out.ask_after_ms > 0 ].join( "|" );
		if ( signature === this.signature ) return;
		this.signature = signature;
		this.begin( out );
	},

	// Whether the open question was settled somewhere else, by an agent or on
	// another page: the table has moved on from the one it was asked about.
	answered( game ) {
		return Boolean( this.out && this.out.state === "ask" && ( this.heardAt !== game.id || this.out.version !== Table.live.version ) );
	},

	// Takes the open question away at once, not after the board has shown the
	// move, and stops asking it.
	withdraw() {
		this.run += 1;
		this.out = null;
		this.seen = this.signature = "";
		this.hush();
		this.render();
	},

	async begin( out ) {
		const run = ++this.run;
		const gone = () => run !== this.run;
		const first = this.heard == null;
		this.out = out;
		this.askedAt = 0;
		// Asked before, by a call that has ended: an answer to it still counts.
		const question = out.questions[ 0 ];
		if ( this.asking && !( question && this.asking.game === Table.game.id && this.asking.version === out.version && this.asking.move === question.move ) ) this.asking = null;
		if ( out.state === "ask" ) this.late = null;
		this.render();
		if ( !( await this.claim() ) || gone() ) return;
		const waits = out.state === "wait" || out.state === "over";
		// Opening a table somebody else is on turn at starts with their next move.
		const happened = first && waits ? "" : out.happened;
		// Heard from its first word on: an answer cuts it short, and it is not
		// said again.
		await this.say( happened , gone , () => { this.heard = out.version; } );
		if ( gone() ) return;
		this.heard = out.version;
		if ( out.state === "paused" ) await this.say( I18n.get( "voice.paused" ) , gone );
		if ( out.state === "default" ) await this.send( "default" , out.default );
		if ( out.state !== "ask" ) return;

		await this.listen( out.ask_after_ms , gone );
		const asks = [ { text: question.ask , prompts_yes: question.prompts_yes } , ...question.other_asks ];
		// A helper may take the time limit away while a question is open.
		const forever = () => this.settings.pace.mode === "no_limit";
		for ( let count = 0; forever() || count < ( out.pace.asks || 2 ); count += 1 ) {
			if ( gone() ) return;
			const ask = asks[ count % asks.length ];
			await Call.quiet( gone );
			if ( gone() ) return;
			this.point( question );
			if ( !this.asking ) {
				this.asking = { game: Table.game.id , version: out.version , move: question.move , began: Date.now() , ended: 0 };
				CallSound.fresh();
			}
			await this.say( ( count === 1 ? question.reason + " " : "" ) + ask.text , gone );
			if ( gone() ) return;
			this.prompted = ask.prompts_yes;
			this.askedAt = Date.now();
			if ( !this.asking.ended ) this.asking.ended = this.askedAt;
			this.asking.latest = this.askedAt;
			this.claim( question );
			await this.listen( forever() ? Math.min( out.pace.wait_ms * Math.pow( 1.5 , count ) , Math.max( this.quietMs , out.pace.wait_ms ) ) : out.pace.wait_ms , gone );
		}
		if ( !gone() ) await this.send( "default" , question.move );
	},

	wait( ms ) { return new Promise( ( resolve ) => window.setTimeout( resolve , ms ) ); },

	// Gives the player time. During a call it does not pass while there is sound or
	// something is being listened to, and some quiet always comes after that.
	async listen( ms , gone ) {
		let left = ms;
		while ( !gone() && ( left > 0 || Call.holds() ) ) {
			const step = Call.live() || Call.holds() ? 100 : left;
			await this.wait( step );
			left = Call.holds() ? Math.max( left , Math.min( ms , 4000 ) ) : left - step;
		}
	},

	// The question the player may be answering now, for js/call.js.
	asked() { return this.late ? this.late.asking : this.asking; },
	isOpen( asked ) {
		if ( this.sending || !asked || !this.shows() ) return false;
		return this.late ? asked === this.late.asking : asked === this.asking && this.out.version === asked.version;
	},

	// An answer heard in a call. A no to a roll that changes nothing is not sent:
	// the next ask comes in its own time.
	hear( answer , asked , more ) {
		if ( !this.isOpen( asked ) ) return;
		if ( this.late ) {
			this.sendLate( answer );
			return;
		}
		if ( answer === "no" && asked.move === "roll" && this.out.tone.roll_no === "ask_again" ) return;
		this.send( answer , asked.move , more );
	},

	// Says a text once what is being said is done, unless it is out of date by
	// then. In simple speech each sentence has a pause after it.
	say( text , gone , started ) {
		if ( !text || !text.trim() ) return Promise.resolve();
		this.saying = this.saying.then( async () => {
			if ( gone && gone() ) return;
			if ( started ) started();
			if ( Call.live() ) {
				await Call.quiet( gone || ( () => false ) );
				if ( gone && gone() ) return;
				await Call.say( text.trim() , this.settings.pace.speech_rate );
				return;
			}
			const simple = this.out ? this.out.tone.simple : this.settings.style.simple;
			const parts = simple ? text.trim().split( /(?<=[.!?])\s+/ ) : [ text ];
			for ( let at = 0; at < parts.length; at += 1 ) {
				if ( at > 0 ) await this.wait( this.pauseMs );
				if ( gone && gone() ) return;
				await Speech.say( parts[ at ] , this.settings.pace.speech_rate );
			}
		} );
		return this.saying;
	},

	// Lights up the stall a question is about.
	point( question ) {
		if ( question.move === "roll" ) return;
		Board.flash( question.move === "buy" ? Table.live.players[ Table.live.you ].at : Number( question.move.split( "_" )[ 1 ] ) );
	},

	// Asks to be the page that speaks; asked is a question just finished.
	async claim( asked ) {
		const canSpeak = Call.live() || ( ( this.aloud || this.standIn ) && Speech.supported() && Speech.unlocked );
		if ( !canSpeak || !this.active() ) {
			this.release();
			return false;
		}
		const body = { page: this.page , on: true , utc_offset_min: -new Date().getTimezoneOffset() };
		if ( asked ) Object.assign( body , { version: this.out.version , move: asked.move } );
		try {
			const out = await Api.gameDo( Table.game.id , "speaking" , body );
			this.claimed = Table.game ? Table.game.id : null;
			this.speaks = out.speaks;
		} catch ( error ) {
			this.speaks = false;
		}
		return this.speaks;
	},

	// Keeps the voice, or takes it over from a page that has gone.
	async renew() {
		if ( this.sending || !( this.aloud || this.standIn || Call.live() ) || !this.active() ) return;
		const had = this.speaks;
		if ( await this.claim() && !had ) this.again();
	},

	release() {
		if ( !this.speaks ) return;
		this.speaks = false;
		Api.gameDo( this.claimed , "speaking" , { page: this.page , on: false } ).catch( () => { /* it lapses by itself */ } );
	},

	press( answer ) {
		if ( this.sending || !this.shows() ) return false;
		if ( this.late ) this.sendLate( answer );
		else this.send( answer , this.out.questions[ 0 ].move );
		return true;
	},

	async send( answer , move , more ) {
		if ( this.sending || !this.out ) return;
		const question = this.out.questions[ 0 ];
		const askedAt = this.askedAt;
		const asking = this.asking;
		// What is still being said belongs to this answer, not to the next question.
		this.asking = null;
		const id = Table.game.id;
		this.run += 1;
		this.sending = true;
		if ( answer !== "default" ) this.hush();
		this.render();
		try {
			const body = { version: this.out.version , move: move , answer: answer , by: answer === "default" ? "game" : "player" };
			if ( answer !== "default" ) body.ms = askedAt ? Date.now() - askedAt : 0;
			if ( answer !== "default" ) Object.assign( body , { how: "tap" } , more );
			if ( answer === "yes" ) body.prompted = askedAt > 0 && this.prompted;
			const out = await Api.gameDo( id , "answer" , body );
			// Only the page that speaks has asked, and answers in words.
			if ( this.speaks ) this.say( out.praise , () => !this.active() );
			this.say( out.said , () => !this.active() );
			this.keepLate( answer === "default" ? question : null , askedAt , asking );
		} catch ( error ) {
			// Answered somewhere else meanwhile: the newer table has the next question.
			if ( error.status !== 409 ) App.showError( error.message );
		}
		await this.catchUp();
	},

	// The buttons stay up for a while after the game moved by itself.
	keepLate( question , askedAt , asking ) {
		this.late = question ? { question: question , askedAt: askedAt , asking: asking } : null;
		const late = this.late;
		if ( late ) window.setTimeout( async () => {
			await Call.quiet( () => this.late !== late );
			if ( this.late !== late ) return;
			this.late = null;
			this.render();
		} , this.lateMs );
	},

	async sendLate( answer ) {
		const late = this.late;
		this.late = null;
		this.sending = true;
		this.run += 1;
		this.hush();
		try {
			await Api.gameDo( Table.game.id , "late-answer" , { answer: answer , by: "player" , ms: Date.now() - late.askedAt } );
		} catch ( error ) {
			if ( error.status !== 409 ) App.showError( error.message );
		}
		await this.catchUp();
	},

	async catchUp() {
		this.sending = false;
		this.out = null;
		this.seen = this.signature = "";
		this.render();
		await Play.load();
		this.update();
	},

	render() {
		const on = this.shows();
		const question = this.late ? this.late.question : on ? this.out.questions[ 0 ] : null;
		const text = question ? question.ask : "";
		if ( Dom.get( "voice-ask" ).textContent !== text ) Dom.text( Dom.get( "voice-ask" ) , text );
		Dom.show( Dom.get( "voice-panel" ) , on );
		// Rolling is asked with a die in sight, and Yes has it in place of its tick.
		const rolls = Boolean( question && question.move === "roll" );
		Dom.show( Dom.get( "voice-dice" ) , rolls );
		Dom.get( "voice-panel" ).classList.toggle( "is-roll" , rolls );
		[ "voice-yes" , "voice-no" ].forEach( ( id ) => { Dom.get( id ).disabled = this.sending; } );
		Dom.get( "voice-panel" ).classList.toggle( "is-late" , Boolean( this.late ) );
		Dom.get( "felt" ).classList.toggle( "is-asking" , on );
		Dom.show( Dom.get( "voice-tap" ) , this.active() && this.aloud && Speech.supported() && !Speech.unlocked );
		if ( Table.shown ) Table.renderPrompt();
	},
};

Shortcuts.register( { id: "voice_yes" , label: "shortcuts.voice_yes" , keys: [ "Y" ] , run: () => Voice.press( "yes" ) } );
Shortcuts.register( { id: "voice_no" , label: "shortcuts.voice_no" , keys: [ "N" ] , run: () => Voice.press( "no" ) } );
