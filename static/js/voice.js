// Yes or no play at the table: one question at a time, out loud and with two
// large buttons. After silence it goes on as the helpers' plan says: it asks
// again, cheers, checks in, and never just stops. With a time limit the game
// makes its default move in the end.
//
// The server has the questions, their words and the pace. This file asks them
// and keeps the time. Only a page with "Ask out loud on this device" on does
// that, and only one at a time (Api.speaking); any other page shows the
// buttons and waits. When an agent does the asking and goes quiet, an open page
// stands in for it until it is back.
const Voice = {
	me: null,
	settings: null,
	key: "park.voice",
	page: Math.random().toString( 36 ).slice( 2 ),
	// Whether this browser asks out loud.
	aloud: false,
	speaks: false,
	// Whether an agent has been heard from at this table lately.
	agentHere: true,
	// A live call has ended by itself: this page speaks in its place.
	standIn: false,
	// This page speaks because the agent has gone quiet.
	isBackup: false,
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
	// The question on the screen, whoever asks it, and since when.
	opened: null,
	// What the helper should know about the silence, or empty.
	note: "",
	// Whether the question asked last had "say yes" in it.
	prompted: false,
	sending: false,
	// The question the game has just answered by itself, while its buttons stay.
	late: null,
	lateMs: 8000,
	renewMs: 8000,
	// Between two sentences, in simple speech.
	pauseMs: 600,
	// After a sound there is this much quiet before the next ask.
	settleMs: 4000,
	// A sound that held an ask back for this long is worth telling the helpers.
	heldMs: 3000,
	// Which "I hear you" comes next.
	heardYou: 0,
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
		if ( !was || was.on !== this.settings.on || was.talker !== this.settings.talker || this.asksRoll( was ) !== this.asksRoll( this.settings ) ) this.again();
		else if ( this.isBackup ) this.renew();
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

	// A call has begun: it joins the game where it is now. The board goes straight
	// to the newest table, and nothing from before is told.
	join() {
		this.heard = null;
		if ( this.active() && Table.running ) Table.snap( Table.live );
		this.again();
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
		const signature = question ? [ Table.game.id , out.version , question.move ].join( "|" ) : "";
		if ( !this.opened || this.opened.signature !== signature ) this.opened = question ? { signature: signature , at: Date.now() } : null;
		this.note = "";
		this.render();
		const wasBackup = this.isBackup;
		if ( !( await this.claim() ) || gone() ) return;
		// The agent has told the news before it went quiet: only the question is open.
		const stepsIn = this.isBackup && !wasBackup && out.state === "ask";
		const waits = out.state === "wait" || out.state === "over";
		// Opening a table somebody else is on turn at starts with their next move, and
		// a call that begins starts with what is open now, not with what came before.
		const happened = stepsIn || ( first && ( waits || Call.live() ) ) ? "" : out.happened;
		// Heard from its first word on: an answer cuts it short, and it is not
		// said again.
		await this.say( happened , gone , () => { this.heard = out.version; } );
		if ( gone() ) return;
		this.heard = out.version;
		if ( out.state === "paused" ) await this.say( I18n.get( "voice.paused" ) , gone );
		if ( out.state === "default" ) await this.send( "default" , out.default );
		if ( out.state !== "ask" ) return;

		const plan = out.silence;
		const from = Date.now();
		await this.listen( () => from + out.ask_after_ms , plan.hold_ms , gone );
		if ( gone() ) return;
		if ( !this.asking ) {
			this.asking = { game: Table.game.id , version: out.version , move: question.move , began: Date.now() , ended: 0 , done: 0 , isLong: false };
			CallSound.fresh();
		}
		const asking = this.asking;
		await this.ask( question , question.ask , question.prompts_yes , gone );
		while ( !gone() ) {
			// Looked up again and again: a helper may change the mode meanwhile.
			const held = await this.listen( () => this.next( out , asking ).at , plan.hold_ms , gone , () => asking.isRepeated );
			if ( gone() ) return;
			// Not counted as one of the plan's asks: those go on after it.
			if ( held === "repeated" ) {
				this.tell( question , "asked" , "again" , Math.round( ( Date.now() - asking.latest ) / 1000 ) );
				await this.ask( question , plan.heard[ this.heardYou++ % plan.heard.length ] , plan.heard_prompts_yes , gone );
				continue;
			}
			const next = this.next( out , asking );
			const seconds = Math.round( ( Date.now() - asking.latest ) / 1000 );
			if ( held > this.heldMs ) this.tell( question , "held" , null , Math.round( held / 1000 ) );
			if ( next.does === "long" ) {
				asking.isLong = true;
				this.tell( question , "long" , null , seconds );
				continue;
			}
			if ( next.does === "pause" ) {
				this.tell( question , "paused" , null , seconds );
				await this.pause();
				return;
			}
			if ( next.does === "play_on" ) {
				if ( asking.isLong ) this.tell( question , "played_on" , null , seconds );
				await this.send( "default" , question.move );
				return;
			}
			asking.done += 1;
			this.tell( question , "asked" , next.prompt.does , seconds );
			if ( next.prompt.does === "note" ) {
				this.note = I18n.get( "voice.silence.note" );
				asking.latest = Date.now();
				Call.render();
			} else {
				await this.ask( question , next.prompt.text , next.prompt.prompts_yes , gone );
			}
		}
	},

	// Repeated words came after the open question, and there was no answer in them:
	// once they are over the player hears that somebody listens, the question again
	// and a gentle reminder. Not for an unsure clip, which may have been the answer.
	repeated( burst ) {
		const asking = this.asking;
		if ( !asking || burst.asked !== asking || !asking.latest || burst.ended < asking.latest ) return;
		if ( !this.out || !this.out.silence.heard.length || Date.now() < Call.unsureUntil ) return;
		asking.isRepeated = true;
	},

	// Says a question, and notes when its last word was over.
	async ask( question , text , promptsYes , gone ) {
		this.point( question );
		const asking = this.asking;
		asking.isRepeated = false;
		await this.say( text , gone );
		if ( gone() ) return;
		this.note = "";
		this.prompted = promptsYes;
		this.askedAt = Date.now();
		if ( !asking.ended ) asking.ended = this.askedAt;
		asking.latest = this.askedAt;
		this.claim( question );
	},

	// What comes next in the silence, and when, as Prompts::due in
	// src/models/voice/silence.rs has it for an agent. With a time limit it is so
	// many asks with the same wait, and then the default move.
	next( out , asking ) {
		const plan = out.silence;
		const pace = this.settings.pace.mode === out.pace.mode ? out.pace : this.settings.pace;
		if ( pace.mode !== "no_limit" ) {
			const prompt = plan.steps.concat( plan.repeat ).filter( ( one ) => one.does !== "note" )[ asking.done ];
			const does = prompt && asking.done + 1 < pace.asks ? "say" : "play_on";
			return { at: asking.latest + pace.wait_ms , does: does , prompt: prompt };
		}
		if ( asking.isLong && plan.long_does !== "keep_asking" ) return { at: asking.latest , does: plan.long_does };
		const over = asking.done - plan.steps.length;
		const prompt = over < 0 ? plan.steps[ asking.done ] : plan.repeat[ over % plan.repeat.length ];
		const at = asking.latest + ( asking.isLong ? Math.max( prompt.after_ms , plan.long_every_ms ) : prompt.after_ms );
		const longAt = asking.began + plan.long_ms;
		return asking.isLong || at < longAt ? { at: at , does: "say" , prompt: prompt } : { at: longAt , does: "long" };
	},

	// Keeps for the helpers what was done in a silence.
	tell( question , event , does , seconds ) {
		Api.gameDo( Table.game.id , "quiet" , { move: question.move , event: event , does: does , seconds: seconds } ).catch( () => { /* only a note */ } );
	},

	async pause() {
		try { await Api.gameDo( Table.game.id , "pause" , { paused: true } ); } catch ( error ) { if ( error.status !== 409 ) App.showError( error.message ); }
		await this.catchUp();
	},

	// How long the question on the screen has been open, for the helper, once
	// that is long.
	longNote() {
		const plan = this.settings && this.settings.silence;
		if ( !plan || !this.opened || !this.out || this.out.state !== "ask" || !this.shows() ) return "";
		const minutes = Math.floor( ( Date.now() - this.opened.at ) / 60000 );
		return minutes >= plan.long_minutes ? Words.fill( "voice.silence.long" , { minutes: minutes } ) : "";
	},

	// The one who should talk is not there yet: what the helper can do about it.
	absent() {
		const talker = this.settings ? this.settings.talker : "";
		if ( !this.shows() || this.speaks || Call.state !== "off" ) return "";
		if ( talker === "agent" && !this.agentHere ) return I18n.get( "voice.talker.absent_agent" );
		if ( talker === "call" && Call.settings && !Call.possible() ) return I18n.get( "voice.talker.absent_call" );
		if ( talker === "device" && !this.aloud ) return I18n.get( "voice.talker.absent_device" );
		return "";
	},

	wait( ms ) { return new Promise( ( resolve ) => window.setTimeout( resolve , ms ) ); },

	// Gives the player time, until the moment at() gives. During a call a sound that
	// may be the player's holds that back, with some quiet after it, but for no
	// longer than most: a noise in the room must not end the asking. Gives how long
	// it was held, or "repeated" as soon as repeated words are over: those are never
	// talked over for a reminder.
	async listen( at , most , gone , repeated ) {
		let settled = 0;
		while ( !gone() ) {
			const now = Date.now();
			const due = at();
			if ( Call.holds() ) settled = now + this.settleMs;
			if ( repeated && repeated() && now >= settled ) return "repeated";
			if ( now >= due && ( now >= settled || now >= Math.max( due + most , Call.unsureUntil ) ) ) return now - due;
			await this.wait( Math.min( 100 , Math.max( 10 , Math.max( due , settled ) - now ) ) );
		}
		return 0;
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
	// then. In simple speech each sentence has a pause after it. What goes with a
	// move on the screen (isNews) does not wait for the player to be quiet.
	say( text , gone , started , isNews ) {
		if ( !text || !text.trim() ) return Promise.resolve();
		this.saying = this.saying.then( async () => {
			if ( gone && gone() ) return;
			if ( started ) started();
			if ( Call.live() ) {
				if ( !isNews ) await Call.quiet( gone || ( () => false ) , Call.gapMs );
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
		const canSay = Speech.supported() && Speech.unlocked;
		const talker = this.settings.talker;
		const isOwn = Call.live() || ( canSay && ( this.standIn || ( this.aloud && talker === "device" ) ) );
		if ( !( isOwn || talker === "agent" ) || !this.active() ) {
			this.release();
			return false;
		}
		// Without a voice of its own the page only stands in, when the server says so.
		const body = { page: this.page , on: isOwn || ( canSay && this.settings.silence.backup ) , backup: !isOwn , utc_offset_min: -new Date().getTimezoneOffset() };
		if ( asked ) Object.assign( body , { version: this.out.version , move: asked.move } );
		try {
			const out = await Api.gameDo( Table.game.id , "speaking" , body );
			this.claimed = Table.game ? Table.game.id : null;
			this.speaks = out.speaks;
			this.agentHere = out.agent_here;
			this.isBackup = out.speaks && !isOwn;
		} catch ( error ) {
			// A request that got lost does not end the asking.
		}
		return this.speaks;
	},

	// Keeps the voice, or takes it over from a page or an agent that has gone. Lets
	// go of it when the agent is back.
	async renew() {
		if ( this.sending || !this.active() ) return;
		const had = this.speaks;
		const has = await this.claim();
		if ( has && !had ) this.again();
		if ( !has && had ) {
			this.run += 1;
			this.hush();
			this.render();
		}
		Call.render();
	},

	release() {
		if ( !this.speaks ) return;
		this.speaks = this.isBackup = false;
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
			await Call.quiet( () => this.late !== late , this.settings.silence.hold_seconds * 1000 );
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
		Dom.show( Dom.get( "voice-tap" ) , this.active() && this.aloud && this.settings.talker === "device" && Speech.supported() && !Speech.unlocked );
		if ( Table.shown ) Table.renderPrompt();
	},
};

Shortcuts.register( { id: "voice_yes" , label: "shortcuts.voice_yes" , keys: [ "Y" ] , run: () => Voice.press( "yes" ) } );
Shortcuts.register( { id: "voice_no" , label: "shortcuts.voice_no" , keys: [ "N" ] , run: () => Voice.press( "no" ) } );
