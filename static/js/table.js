// The board on the screen: what it shows now, and how it gets to the next
// state. The server's view is always the truth. A new one is walked to line
// by line of its log, die, hops, coins and cards, and then taken as it is, so
// a skipped or half-played animation never leaves the board wrong.
//
// Play (play.js) loads the views; Replay (replay.js) hands over old ones.
const Table = {
	me: null,
	game: null,
	// The newest view from the server.
	live: null,
	// What the board shows: a copy the log's lines change one by one.
	shown: null,
	target: null,
	running: false,
	// Goes up to stop whatever is being animated.
	run: 0,
	rolling: false,
	replaying: false,
	// Called when the board has caught up.
	onSettled: null,

	init( me ) {
		this.me = me;
		Board.onPress = ( at ) => this.press( at );
		document.querySelectorAll( ".die-icon" ).forEach( ( icon ) => icon.replaceChildren( Art.die( Number( icon.dataset.die ) ) ) );
		Dom.onPress( Dom.get( "table-roll" ) , () => this.roll() );
		Dom.get( "table-info-close" ).addEventListener( "click" , () => this.closeInfo() );
		// The stage, not the felt: it also shrinks when the replay bar shows.
		new ResizeObserver( () => this.fit() ).observe( Dom.get( "table-stage" ) );
		// Buttons beside the players come and go. Its own padding is not a new size.
		new ResizeObserver( () => this.center() ).observe( Dom.get( "table-players" ) , { box: "border-box" } );
		this.reduced = window.matchMedia( "(prefers-reduced-motion: reduce)" );
	},

	// The board turns to whichever way gives the bigger spaces.
	fit() {
		const stage = Dom.get( "table-stage" );
		const wide = stage.clientWidth;
		const high = stage.clientHeight;
		if ( !Board.spaces || !this.shown || wide < 50 || high < 50 ) return;
		const [ long , short ] = Board.extent( false ).map( ( size ) => size / Board.cell );
		const lying = Math.min( wide / long , high / short );
		const standing = Math.min( wide / short , high / long );
		const tall = standing > lying;
		const cell = Math.floor( Math.max( lying , standing ) );
		const holder = Dom.get( "table-board" );
		holder.style.setProperty( "--cell" , cell + "px" );
		holder.style.setProperty( "--across" , tall ? short : long );
		holder.style.setProperty( "--down" , tall ? long : short );
		holder.style.setProperty( "--depth" , Board.depth() / Board.cell );
		holder.classList.toggle( "has-center" , Board.pictured() );
		// Under a picture a name needs a larger space than by itself.
		holder.classList.toggle( "has-names" , PlaySettings.mine.names );
		holder.classList.toggle( "is-named" , PlaySettings.mine.names && cell >= 64 );
		Dom.get( "felt" ).classList.toggle( "is-quiet" , Board.look.ground === "quiet" );
		const turned = Board.tall !== tall || !Board.svg;
		Board.draw( Dom.get( "table-map" ) , tall );
		if ( turned ) this.paint();
		this.center();
	},

	// The players on the bar stand over the middle of the board, whatever is
	// beside them. Where the bar has no room for that they come as near as they can.
	center() {
		const bar = Dom.get( "table-players" );
		const box = bar.getBoundingClientRect();
		const board = Dom.get( "table-board" ).getBoundingClientRect();
		const count = bar.children.length;
		if ( !count || !box.width || !board.width ) return;
		const style = window.getComputedStyle( bar );
		const rem = parseFloat( window.getComputedStyle( document.documentElement ).fontSize );
		const wide = ( name ) => count * parseFloat( style.getPropertyValue( name ) ) * rem + ( count - 1 ) * parseFloat( style.columnGap );
		const middle = board.left + board.width / 2;
		const even = 2 * Math.min( middle - box.left , box.right - middle );
		const width = Math.min( box.width , wide( "--most" ) , Math.max( even , wide( "--least" ) ) );
		const left = Math.max( box.left , Math.min( middle - width / 2 , box.right - width ) );
		bar.style.paddingLeft = left - box.left + "px";
		bar.style.paddingRight = Math.max( 0 , box.right - left - width ) + "px";
	},

	close() {
		this.run += 1;
		this.game = this.live = this.shown = this.target = null;
		this.running = this.rolling = this.replaying = false;
		Shown.tell();
		this.closeInfo();
	},

	copy( view ) {
		return {
			players: view.players.map( ( player ) => Object.assign( {} , player ) ),
			owners: view.owners.slice(),
			rules: view.rules,
			well: view.well,
			turn: view.turn,
			phase: view.phase,
			choices: view.choices.slice(),
			winners: view.winners.slice(),
			round: view.round,
			closing: view.closing,
			version: view.version,
			you: view.you,
			legal: view.legal,
			log: view.log,
			line: "",
		};
	},

	// The newest table and view from the server.
	show( game , view ) {
		const other = !this.game || this.game.id !== game.id;
		this.game = game;
		// The animations that style.css runs keep the same pace.
		const play = Dom.get( "table-play" );
		play.style.setProperty( "--pace" , this.pace() );
		play.classList.toggle( "is-steady" , Steady.beat() > 0 );
		if ( Steady.beat() ) play.style.setProperty( "--beat" , Steady.beat() + "ms" );
		else play.style.removeProperty( "--beat" );
		if ( !view ) return;
		this.live = view;
		if ( this.replaying ) return;
		if ( other || !this.shown ) this.snap( view );
		else this.play( view );
	},

	// Shows a view as it is.
	snap( view ) {
		this.run += 1;
		this.running = false;
		this.target = view;
		this.shown = this.copy( view );
		// Who goes first is already said by whose turn it is.
		const last = view.log.filter( ( entry ) => entry.kind !== "started" ).pop();
		this.shown.line = last ? Words.line( last , view.players ) : "";
		const die = view.log.filter( ( entry ) => entry.kind === "rolled" ).pop();
		this.face( die ? die.args.die : 1 );
		this.hideCard();
		this.fit();
		this.paint();
		this.settle();
	},

	// Walks to a newer view.
	play( view ) {
		if ( view.version < this.shown.version ) return;
		this.target = view;
		if ( view.version === this.shown.version ) {
			if ( !this.running ) {
				// Someone took over a seat, or an option changed: nothing moved.
				const line = this.shown.line;
				this.shown = this.copy( view );
				this.shown.line = line;
				this.paint();
			}
			return;
		}
		if ( document.hidden || view.version - this.shown.version > 6 ) {
			this.snap( view );
			return;
		}
		if ( !this.running ) this.catchUp();
	},

	async catchUp() {
		this.running = true;
		Shown.tell();
		const run = ++this.run;
		while ( this.target.version > this.shown.version ) {
			const view = this.target;
			const version = this.shown.version + 1;
			const lines = view.log.filter( ( entry ) => entry.v === version );
			// These put a whole board back: there is nothing to walk.
			if ( lines.some( ( entry ) => [ "undo" , "redo" , "back" , "late" , "restarted" ].includes( entry.kind ) ) ) {
				this.snap( view );
				return;
			}
			await Narrate.load( version );
			if ( run !== this.run ) return;
			for ( const entry of lines ) {
				// A roll is told when the die lies still, and a walk at its end.
				if ( entry.kind !== "rolled" && ( entry.kind !== "moved" || entry.args.carried ) ) Narrate.seen( entry );
				await ( Steady.beat() ? Steady : this ).step( entry , view );
				if ( run !== this.run ) return;
				Narrate.seen( entry );
				await Narrate.done();
				if ( run !== this.run ) return;
			}
			Narrate.told( version );
			this.shown.version = version;
			Shown.tell();
			if ( !Steady.beat() ) this.shown.round = view.round;
			else if ( this.target.version === version ) {
				await Steady.arrive();
				if ( run !== this.run ) return;
			}
		}
		const line = this.shown.line;
		this.shown = this.copy( this.target );
		this.shown.line = line;
		this.running = false;
		this.hideCard();
		this.paint();
		this.settle();
	},

	settle() {
		Shown.tell();
		if ( this.shown.phase === "finished" && !this.replaying ) this.renderResult();
		if ( this.onSettled ) this.onSettled();
	},

	// How long a move takes to show at the table's speed, against the usual.
	// src/tables.rs has the same numbers, to leave each move its time.
	pace() {
		const pace = { 800: 0.35 , 1500: 0.6 , 4000: 1.7 , 6000: 2.6 , 10000: 4 , 15000: 6.5 , 25000: 10 }[ this.game.pace_ms ] || 1;
		return this.replaying ? Math.max( 1 , pace ) : pace;
	},

	// At the slow speeds, or for who wants it, nothing flickers: the die rocks,
	// and one coin flies.
	calm() { return this.pace() > 1 || PlaySettings.mine.motion === "gentle" || this.soft(); },

	// Nothing rocks, hops, flies or flashes: things fade, and players glide.
	soft() { return PlaySettings.mine.motion === "soft"; },

	// Nothing moves, by the device's setting or the person's own.
	still() { return this.reduced.matches || PlaySettings.mine.motion === "none"; },

	// The same, and less when moves have piled up. A slow table hurries only
	// when it is far behind.
	speed() {
		const behind = this.target.version - this.shown.version;
		const pace = this.pace();
		if ( pace > 1 ) return behind > 3 ? pace * 0.5 : pace;
		return behind > 2 ? pace * 0.4 : behind > 1 ? pace * 0.7 : pace;
	},

	wait( ms ) { return new Promise( ( resolve ) => window.setTimeout( resolve , ms * this.speed() ) ); },

	// ---- one line of the log ---------------------------------------------------

	async step( entry , view ) {
		const now = this.shown;
		const args = entry.args || {};
		const player = entry.seat == null ? null : now.players[ entry.seat ];
		const run = this.run;
		if ( entry.kind !== "moved" || args.carried ) now.line = Words.line( entry , view.players );
		if ( player ) now.turn = entry.seat;
		switch ( entry.kind ) {
		case "rolled":
			this.hideCard();
			this.paint();
			await this.tumble( args.die , () => Narrate.seen( entry ) );
			break;
		case "moved":
			await this.walk( entry.seat , args , run );
			break;
		case "pocket_money":
			player.cash += args.amount;
			Sound.play( "coin" );
			this.fly( Board.box( 0 ) , this.purse( entry.seat ) , args.amount );
			this.paint();
			await this.wait( 450 );
			break;
		case "bought":
			player.cash -= args.amount;
			player.signs -= 1;
			now.owners[ args.space ] = entry.seat;
			Sound.play( "buy" );
			this.fly( this.purse( entry.seat ) , Board.box( args.space ) , args.amount );
			this.paint();
			Board.flash( args.space );
			await this.wait( 800 );
			break;
		case "short":
		case "show":
		case "puddle": {
			player.cash -= args.amount;
			const toWell = entry.kind !== "short" && now.rules === "classic";
			if ( toWell ) now.well += args.amount;
			Sound.play( entry.kind === "puddle" ? "splash" : "pay" );
			this.fly( this.purse( entry.seat ) , Board.box( toWell ? Board.wellAt() : args.space ) , args.amount );
			this.paint();
			await this.wait( 800 );
			break;
		}
		case "paid_rent":
			player.cash -= args.amount;
			now.players[ args.to ].cash += args.amount;
			Sound.play( "pay" );
			Board.flash( args.space );
			this.fly( this.purse( entry.seat ) , this.purse( args.to ) , args.amount );
			this.paint();
			await this.wait( 900 );
			break;
		case "well":
			player.cash += args.amount;
			now.well = 0;
			if ( args.amount > 0 ) {
				Sound.play( "win" );
				this.fly( Board.box( Board.wellAt() ) , this.purse( entry.seat ) , args.amount );
			}
			this.paint();
			await this.wait( 900 );
			break;
		case "card":
			Sound.play( "card" );
			this.paint();
			this.showCard( args , now.line );
			await this.wait( 1700 );
			break;
		case "free_stall":
			this.hideCard();
			player.signs -= 1;
			if ( args.replaced != null ) now.players[ args.replaced ].signs += 1;
			now.owners[ args.space ] = entry.seat;
			now.choices = [];
			Sound.play( "buy" );
			this.paint();
			Board.flash( args.space );
			await this.wait( 800 );
			break;
		case "finished":
			Sound.play( "win" );
			this.paint();
			await this.wait( 900 );
			break;
		case "started":
			break;
		default:
			this.paint();
			await this.wait( 650 );
		}
	},

	async walk( seat , args , run ) {
		const player = this.shown.players[ seat ];
		if ( args.carried || this.still() ) {
			player.at = args.to;
			this.paintTokens();
			await this.wait( 500 );
			return;
		}
		const path = this.path( args );
		const steps = path.length;
		if ( this.soft() ) {
			const time = steps * ( steps > 8 ? 110 : 210 );
			player.at = args.to;
			Board.glide( this.shown.players , seat , path , time * this.speed() );
			Sound.play( "hop" );
			await this.wait( time );
			if ( run !== this.run ) return;
			this.paintTokens();
		} else for ( const at of path ) {
			player.at = at;
			this.paintTokens();
			Board.hop( seat , 190 * this.speed() );
			Sound.play( "hop" );
			// A card may send someone most of the way around: walk that faster.
			await this.wait( steps > 8 ? 110 : 210 );
			if ( run !== this.run ) return;
		}
		this.hideCard();
		await this.wait( 150 );
	},

	// The spaces a move goes over, the last one included.
	path( args ) {
		const around = Board.spaces.length;
		return Array.from( { length: ( args.to - args.from + around ) % around } , ( each , count ) => ( args.from + count + 1 ) % around );
	},

	// What has just changed fades in, at the slowest speeds or for who wants it.
	soften( node ) {
		if ( !node || !node.animate || this.still() || !( Steady.beat() || this.soft() ) ) return;
		node.animate( [ { opacity: 0.1 } , {} ] , { duration: Steady.beat() ? 0.5 * Steady.beat() : 400 * this.speed() , easing: "ease-in-out" } );
	},

	face( value ) {
		const die = Dom.get( "table-die" );
		die.replaceChildren( Art.die( value ) );
		die.setAttribute( "aria-label" , Words.fill( "table.die_label" , { die: value } ) );
	},

	async tumble( value , landed ) {
		const die = Dom.get( "table-die" );
		Sound.play( "roll" );
		if ( !this.still() ) {
			const calm = this.calm();
			if ( !this.soft() ) die.classList.add( calm ? "is-rocking" : "is-tumbling" );
			if ( calm ) await this.wait( 510 );
			else {
				for ( let turn = 0; turn < 6; turn += 1 ) {
					this.face( 1 + Math.floor( Math.random() * 6 ) );
					await this.wait( 85 );
				}
			}
			die.classList.remove( "is-tumbling" , "is-rocking" );
		}
		this.face( value );
		this.soften( die );
		landed();
		await this.wait( 420 );
	},

	// Where a player's money shows: on the bar, else in the side panel, else
	// the player's own piece.
	purse( seat ) {
		const row = Dom.get( "play-players" ).children[ seat ];
		const places = [ Dom.get( "table-players" ).querySelector( '[data-seat="' + seat + '"] .money' ) , row && row.querySelector( ".money" ) ];
		const purse = places.find( ( place ) => place && place.getClientRects().length > 0 && window.getComputedStyle( place ).visibility !== "hidden" );
		return ( purse || Board.tokens[ seat ] ).getBoundingClientRect();
	},

	// Up to five coins, or one when calm, from one place on the screen to
	// another. Whether any flew.
	fly( from , to , amount ) {
		if ( this.still() || this.soft() || !document.body.animate ) return false;
		for ( let count = 0; count < Math.min( this.calm() ? 1 : 5 , amount ); count += 1 ) {
			const coin = Art.picture( "coin" , "flyer" );
			document.body.appendChild( coin );
			const point = ( box ) => "translate(" + ( box.left + box.width / 2 - 12 ) + "px, " + ( box.top + box.height / 2 - 12 ) + "px)";
			const move = coin.animate( [ { transform: point( from ) } , { transform: point( to ) } ],
				{ duration: Steady.beat() ? 0.8 * Steady.beat() : 620 * this.speed() , delay: count * 70 * this.speed() , easing: "cubic-bezier(0.4, 0, 0.3, 1)" , fill: "both" } );
			move.onfinish = move.oncancel = () => coin.remove();
		}
		return true;
	},

	// ---- drawing ---------------------------------------------------------------

	paint() {
		if ( !this.shown || !Board.svg ) return;
		const now = this.shown;
		Board.setOwners( now.owners , now.players );
		Board.setWell( now.rules === "classic" ? now.well : null );
		this.paintTokens();
		this.renderPlayers();
		this.renderPrompt();
	},

	paintTokens() {
		if ( !Board.svg ) return;
		Board.setTokens( this.shown.players , this.shown.phase === "finished" ? null : this.shown.turn );
	},

	groupsOf( seat ) {
		const mine = [];
		Board.spaces.forEach( ( space , at ) => {
			if ( space.group == null || this.shown.owners[ at ] !== seat ) return;
			const had = mine.find( ( item ) => item.group === space.group );
			if ( had ) had.count += 1;
			else mine.push( { group: space.group , count: 1 } );
		} );
		return mine;
	},

	stallChip( item ) {
		const look = Art.groups[ item.group ];
		const chip = Dom.el( "span" , { class: "stall-chip" + ( item.count === 2 ? " is-pair" : "" ) , children: [ Art.symbol( item.group ) ] } );
		chip.style.setProperty( "--chip" , look.color );
		chip.style.setProperty( "--chip-ink" , look.ink );
		if ( item.count === 2 ) chip.appendChild( Dom.el( "span" , { class: "stall-chip-double" , text: "×2" } ) );
		return chip;
	},

	renderPlayers() {
		const now = this.shown;
		const over = now.phase === "finished";
		Dom.get( "table-players" ).replaceChildren( ...now.players.map( ( player , seat ) => {
			const signs = Words.fill( player.signs === 1 ? "table.signs_one" : "table.signs" , { count: player.signs } );
			const card = Dom.el( "div" , {
				class: "player" + ( seat === now.turn && !over ? " is-turn" : "" ) + ( now.winners.includes( seat ) ? " is-winner" : "" ),
				attrs: { "data-seat": seat , role: "listitem" , title: player.name },
				children: [
					Art.face( player.character , "player-face" ),
					Dom.el( "div" , { class: "player-body" , children: [
						Dom.el( "div" , { class: "player-name" , text: seat === now.you ? I18n.get( "table.you" ) : player.name } ),
						Dom.el( "div" , { class: "player-line" , children: [
							Art.money( player.cash ),
							Dom.el( "span" , { class: "player-signs" , text: "⚑ " + player.signs , attrs: { title: signs , "aria-label": signs , role: "img" } } ),
						] } ),
					] } ),
					Dom.el( "div" , { class: "player-stalls" , children: this.groupsOf( seat ).map( ( item ) => this.stallChip( item ) ) } ),
				],
			} );
			card.style.setProperty( "--player" , Art.characters[ player.character ].color );
			return card;
		} ) );
		this.center();
	},

	// What the middle of the board says and asks.
	renderPrompt() {
		const now = this.shown;
		const settled = !this.running && !this.replaying;
		const legal = settled && this.live ? this.live.legal : { roll: false , place: [] , buy: false };
		// Yes and No stand in for every other button.
		const asking = Voice.shows();
		const turn = now.players[ now.turn ];
		const mine = now.you != null && now.turn === now.you;
		const over = now.phase === "finished";
		let status = "";
		if ( over ) status = now.winners.length ? Words.fill( now.winners.length > 1 ? "table.tie" : "table.won" , { winners: Words.list( now.winners.map( ( seat ) => now.players[ seat ].name ) ) } ) : I18n.get( "table.ended" );
		else if ( this.game && this.game.paused && settled ) status = I18n.get( "table.paused" );
		else if ( this.game && this.game.held && settled ) status = I18n.get( "table.held" );
		else if ( now.phase === "choose" ) status = mine ? I18n.get( "table.choose_yours" ) : Words.fill( "table.choose_theirs" , { name: turn.name } );
		else if ( now.phase === "buy" ) status = Words.fill( mine ? "table.buy_yours" : "table.buy_theirs" , { name: turn.name , space: Board.name( turn.at ) , price: Board.spaces[ turn.at ].price } );
		else status = mine ? I18n.get( "table.your_turn" ) : Words.fill( "table.their_turn" , { name: turn.name } );
		const line = Dom.get( "table-line" );
		const said = Dom.get( "table-status" );
		[ [ line , now.line ] , [ said , status ] ].filter( ( [ node , text ] ) => node.textContent !== text ).forEach( ( [ node , text ] ) => {
			Dom.text( node , text );
			this.soften( node );
		} );

		const roll = Dom.get( "table-roll" );
		const paused = Boolean( this.game && this.game.paused );
		const may = legal.roll && !this.rolling && !paused;
		if ( may && roll.disabled ) Sound.play( "turn" );
		// At the slowest speeds it comes back by itself, once all else is shown.
		const waits = Steady.beat() > 0 && !settled && roll.hidden;
		Dom.show( roll , now.you != null && !over && !this.replaying && !asking && !waits && now.phase === "roll" );
		roll.disabled = !may;
		const choices = this.rolling || asking || paused ? [] : legal.place;
		Board.setChoices( choices );
		Dom.get( "table-choices" ).replaceChildren( ...choices.map( ( at ) => {
			const owner = now.owners[ at ];
			const button = Dom.el( "button" , { class: "btn btn-light choice-button" , attrs: { type: "button" , "data-write": "" } , children: [
				Art.spaceImage( Board.spaces[ at ].image ),
				Dom.el( "span" , { text: owner == null ? Board.name( at ) : Words.fill( "table.choose_replace" , { space: Board.name( at ) , name: now.players[ owner ].name } ) } ),
			] , on: { click: () => this.place( at ) } } );
			return button;
		} ) );
		if ( legal.buy && !this.rolling && !asking && !paused ) {
			const button = ( label , look , run ) => Dom.el( "button" , { class: "btn btn-lg " + look , text: I18n.get( label ) , attrs: { type: "button" , "data-write": "" } , on: { click: run } } );
			Dom.get( "table-choices" ).replaceChildren( button( "table.buy" , "btn-primary" , () => this.move( "buy" ) ) , button( "table.pass" , "btn-light" , () => this.move( "pass" ) ) );
		}
		Dom.show( Dom.get( "table-resume" ) , Boolean( settled && this.game && ( this.game.held || paused ) && !over && now.you != null ) );
		if ( !over || this.replaying ) Dom.show( Dom.get( "table-result" ) , false );
		const closing = now.closing > 0 ? Words.fill( "table.round_of" , { round: now.round , closing: now.closing } ) : Words.fill( "table.round" , { round: now.round } );
		Dom.text( Dom.get( "table-round" ) , closing );
		Dom.get( "felt" ).classList.toggle( "is-mine" , mine && !over && ( settled || ( Steady.beat() > 0 && !this.replaying ) ) );
	},

	showCard( args , line ) {
		const card = Dom.get( "table-card" );
		const picture = args.go_to == null ? Art.symbol( args.free_stall , "card-art card-symbol" ) : Art.spaceImage( Board.spaces[ args.go_to ].image , "card-art" );
		if ( args.free_stall != null ) picture.style.color = Art.groups[ args.free_stall ].color;
		card.replaceChildren(
			Dom.el( "div" , { class: "card-kind" , text: I18n.get( args.go_to == null ? "table.card_stall" : "table.card_go" ) } ),
			picture,
			Dom.el( "div" , { class: "card-words" , text: line } ),
		);
		Dom.show( card , true );
	},

	hideCard() { Dom.show( Dom.get( "table-card" ) , false ); },

	// ---- the end ---------------------------------------------------------------

	renderResult() {
		const now = this.shown;
		const panel = Dom.get( "table-result" );
		const order = now.players.map( ( player , seat ) => seat ).sort( ( a , b ) => now.players[ b ].cash - now.players[ a ].cash );
		const rank = ( seat ) => 1 + now.players.filter( ( player ) => player.cash > now.players[ seat ].cash ).length;
		const won = now.winners.length > 0;
		const seated = now.you != null;
		const next = this.game.next_id;
		panel.replaceChildren(
			Dom.el( "h3" , { class: "h4 mb-0" , text: Dom.get( "table-status" ).textContent } ),
			Dom.el( "ol" , { class: "result-list" , children: order.map( ( seat ) => Dom.el( "li" , { class: "result-row" + ( now.winners.includes( seat ) ? " is-winner" : "" ) , children: [
				Dom.el( "span" , { class: "result-rank" , text: won ? rank( seat ) : "" } ),
				Art.face( now.players[ seat ].character , "player-face" ),
				Dom.el( "span" , { class: "result-name text-truncate" , text: now.players[ seat ].name } ),
				Art.money( now.players[ seat ].cash ),
			] } ) ) } ),
			Dom.el( "div" , { class: "d-flex flex-wrap justify-content-center gap-2" , children: [
				( seated || next ) && Dom.el( "button" , { class: "btn btn-primary btn-lg" , text: I18n.get( next ? "table.next_table" : "table.play_again" ) , attrs: Object.assign( { type: "button" } , next ? {} : { "data-write": "" } ) , on: { click: () => this.again() } } ),
				Dom.el( "button" , { class: "btn btn-outline-secondary btn-lg" , text: I18n.get( "replay.watch" ) , attrs: { type: "button" } , on: { click: () => Replay.enter() } } ),
			].filter( Boolean ) } ),
		);
		Dom.show( panel , true );
	},

	async again() {
		try {
			const seated = this.shown.you != null;
			const id = seated ? ( await Api.playAgain( this.game.id ) ).game.id : this.game.next_id;
			Nav.go( "/games/" + id );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	// ---- moves -----------------------------------------------------------------

	roll() { return this.move( "roll" ); },
	place( at ) { return this.move( "place" , at ); },

	// The nth of the stalls being offered.
	pick( n ) {
		if ( Nav.current() !== "play" || !this.live || this.replaying || this.running || Voice.shows() ) return false;
		const at = this.live.legal.place[ n ];
		if ( at == null ) return false;
		this.place( at );
		return true;
	},

	// The move carries the version it answers, so a second press, or one made
	// against an old board, is refused by the server rather than played.
	async move( action , space ) {
		if ( this.rolling || this.running || !this.live ) return;
		const legal = this.live.legal;
		if ( !( action === "roll" ? legal.roll : action === "place" ? legal.place.includes( space ) : legal.buy ) ) return;
		this.rolling = true;
		this.closeInfo();
		this.renderPrompt();
		try {
			const out = await Api.move( this.game.id , action , this.live.version , space );
			this.rolling = false;
			Play.take( out );
		} catch ( error ) {
			this.rolling = false;
			if ( error.status !== 409 ) App.showError( error.message );
			await Play.load();
			if ( this.shown ) this.renderPrompt();
		}
	},

	// The roll shortcut: Space and Enter, unless a button has the focus and
	// wants the press itself.
	key( event ) {
		if ( Nav.current() !== "play" || !this.live || this.replaying ) return false;
		const on = event.target.closest ? event.target.closest( "button, a, select, input, [role=button], [role=tab]" ) : null;
		if ( on && on.id !== "table-roll" ) return false;
		if ( Voice.shows() ) return Voice.press( "yes" );
		if ( this.live.phase !== "roll" ) return false;
		this.roll();
		return true;
	},

	// ---- a closer look at a space -----------------------------------------------

	press( at ) {
		if ( !this.running && !this.replaying && !Voice.shows() && this.live.legal.place.includes( at ) ) {
			this.place( at );
			return;
		}
		const space = Board.spaces[ at ];
		const owner = this.shown.owners[ at ];
		const classic = this.shown.rules === "classic" && [ "show" , "puddle" , "well" ].includes( space.kind );
		const lines = [ Words.fill( "about_space." + space.kind + ( classic ? "_classic" : "" ) , { price: space.price , double: space.price * 2 , well: this.shown.well , meadow_name: Board.named( "meadow" ) , well_name: Board.named( "well" ) } ) ];
		if ( space.kind === "stall" ) {
			const other = Board.spaces.findIndex( ( each , index ) => each.group === space.group && index !== at );
			lines.push( Words.fill( "table.pair_with" , { space: Board.name( other ) } ) );
			lines.push( owner == null ? I18n.get( "table.nobody_owns" ) : Words.fill( "table.owner_is" , { name: this.shown.players[ owner ].name } ) );
		}
		Dom.get( "table-info-art" ).replaceChildren( Art.spaceImage( space.image , "info-art" ) );
		Dom.text( Dom.get( "table-info-name" ) , Board.name( at ) );
		Dom.get( "table-info-text" ).replaceChildren( ...lines.map( ( text ) => Dom.el( "p" , { class: "mb-1" , text: text } ) ) );
		this.infoAt = at;
		Dom.show( Dom.get( "table-info" ) , true );
		Dom.get( "table-info-close" ).focus( { preventScroll: true } );
	},

	closeInfo() {
		const info = Dom.get( "table-info" );
		if ( info.hidden ) return false;
		const back = info.contains( document.activeElement );
		Dom.show( info , false );
		if ( back && Board.tiles[ this.infoAt ] ) Board.tiles[ this.infoAt ].focus( { preventScroll: true } );
		return true;
	},
};

Shortcuts.register( { id: "roll" , label: "shortcuts.roll" , keys: [ "Space" , "Enter" ] , run: ( event ) => Table.key( event ) } );
Shortcuts.register( { id: "pick_1" , label: "shortcuts.pick_1" , keys: [ "1" ] , run: () => Table.pick( 0 ) } );
Shortcuts.register( { id: "pick_2" , label: "shortcuts.pick_2" , keys: [ "2" ] , run: () => Table.pick( 1 ) } );
Shortcuts.register( { id: "close_info" , label: "shortcuts.close_info" , keys: [ "Escape" ] , run: () => Table.closeInfo() } );
