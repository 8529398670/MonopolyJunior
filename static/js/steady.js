// The three slowest speeds: one thing at a time. A move is a list of things,
// each a function that changes a single thing on the screen, and each gets a
// beat to itself. A thing that returns false had nothing to show and takes no
// time. Every movement is shorter than its beat, so there is a rest after it.
//
// src/tables.rs counts the same beats, to leave each move its time.
const Steady = {
	// How long a beat is, by the table's speed.
	beats: { 10000: 1200 , 15000: 2000 , 25000: 3000 },
	// A hop's share of a beat.
	hop: 0.75,
	// Someone sent further than this glides there in one movement.
	hops: 8,

	// Zero at the other speeds, which table.js shows by itself.
	beat() { return ( Table.game && this.beats[ Table.game.pace_ms ] ) || 0; },

	rest( beats ) { return new Promise( ( resolve ) => window.setTimeout( resolve , beats * this.beat() ) ); },

	// Whether it got to the end: something else may have taken over the board.
	async each( things ) {
		const run = Table.run;
		for ( const thing of things ) {
			if ( thing() === false ) continue;
			await this.rest( 1 );
			if ( run !== Table.run ) return false;
		}
		return true;
	},

	// One line of the log.
	step( entry , view ) {
		const now = Table.shown;
		const args = entry.args || {};
		const seat = entry.seat;
		const player = seat == null ? null : now.players[ seat ];
		const say = () => {
			now.line = Words.line( entry , view.players );
			Table.renderPrompt();
		};
		const coin = ( sound , from , to ) => () => {
			if ( !args.amount ) return false;
			Sound.play( sound );
			return Table.fly( from() , to() , args.amount );
		};
		const purse = ( whose ) => () => Table.purse( whose );
		const space = ( at ) => () => Board.box( at );
		const cash = ( whose , amount ) => () => {
			if ( !amount ) return false;
			now.players[ whose ].cash += amount;
			this.bar( whose );
			return true;
		};
		const well = ( amount ) => () => {
			if ( now.rules !== "classic" || now.well === amount() ) return false;
			now.well = amount();
			Board.setWell( now.well );
			return true;
		};
		const sign = ( at ) => () => {
			Board.setOwners( now.owners , now.players );
			Table.soften( Board.signs[ at ] );
			Board.flash( at );
		};
		switch ( entry.kind ) {
		case "started":
			return true;
		case "rolled":
			return this.each( [ () => this.rock() , () => {
				this.land( args.die );
				Narrate.seen( entry );
			} , say ] );
		case "moved":
			return this.walk( seat , args , say );
		case "pocket_money":
			return this.each( [ say , coin( "coin" , space( 0 ) , purse( seat ) ) , cash( seat , args.amount ) ] );
		case "bought":
			return this.each( [ say , coin( "buy" , purse( seat ) , space( args.space ) ) , () => {
				player.cash -= args.amount;
				player.signs -= 1;
				now.owners[ args.space ] = seat;
				this.bar( seat );
			} , sign( args.space ) ] );
		case "short":
		case "show":
		case "puddle": {
			const toWell = entry.kind !== "short" && now.rules === "classic";
			return this.each( [
				say,
				coin( entry.kind === "puddle" ? "splash" : "pay" , purse( seat ) , space( toWell ? Board.wellAt() : args.space ) ),
				cash( seat , -args.amount ),
				well( () => now.well + ( toWell ? args.amount : 0 ) ),
			] );
		}
		case "paid_rent":
			return this.each( [ say , coin( "pay" , purse( seat ) , purse( args.to ) ) , cash( seat , -args.amount ) , cash( args.to , args.amount ) ] );
		case "well":
			return this.each( [ say , well( () => 0 ) , coin( "win" , space( Board.wellAt() ) , purse( seat ) ) , cash( seat , args.amount ) ] );
		case "card":
			return this.card( args , () => {
				now.line = Words.line( entry , view.players );
				Sound.play( "card" );
				Table.showCard( args , now.line );
				Table.renderPrompt();
			} );
		case "free_stall":
			return this.each( [ say , () => {
				player.signs -= 1;
				now.owners[ args.space ] = seat;
				now.choices = [];
				this.bar( seat );
			} , () => {
				if ( args.replaced == null ) return false;
				now.players[ args.replaced ].signs += 1;
				this.bar( args.replaced );
				return true;
			} , sign( args.space ) ] );
		case "finished":
			Sound.play( "win" );
			return this.each( [ say ] );
		default:
			return this.each( [ say ] );
		}
	},

	// The bar across the top, with one player on it changed.
	bar( seat ) {
		Table.renderPlayers();
		const card = Dom.get( "table-players" ).children[ seat ];
		if ( card ) Table.soften( card );
	},

	rock() {
		Sound.play( "hop" );
		if ( Table.still() || Table.soft() ) return false;
		Dom.get( "table-die" ).classList.add( "is-rocking" );
		return true;
	},

	land( value ) {
		const die = Dom.get( "table-die" );
		die.classList.remove( "is-rocking" );
		Table.face( value );
		Table.soften( die );
	},

	// Up for three beats longer than anything else, to be read.
	async card( args , show ) {
		const run = Table.run;
		show();
		await this.rest( 4 );
		if ( run !== Table.run ) return false;
		return this.each( [ () => {
			const hide = () => {
				if ( run !== Table.run ) return;
				Table.hideCard();
				Table.soften( Dom.get( "table-line" ) );
			};
			const card = Dom.get( "table-card" );
			if ( Table.still() || !card.animate ) hide();
			else card.animate( [ { opacity: 1 } , { opacity: 0 } ] , { duration: 0.4 * this.beat() , easing: "ease-in-out" , fill: "none" } ).onfinish = hide;
		} ] );
	},

	// Only the walker moves. Whoever stands where they stop makes room afterwards.
	async walk( seat , args , say ) {
		const run = Table.run;
		const now = Table.shown;
		const player = now.players[ seat ];
		const room = () => Board.setTokens( now.players , now.turn );
		if ( args.carried || Table.still() ) {
			return this.each( [ () => ( args.carried ? say() : false ) , () => {
				player.at = args.to;
				Board.setTokens( now.players , now.turn , seat );
			} , room ] );
		}
		const path = Table.path( args );
		if ( Table.soft() || path.length > this.hops ) {
			const beats = this.hop * Math.min( path.length , this.hops );
			Sound.play( "hop" );
			player.at = args.to;
			Board.glide( now.players , seat , path , ( beats - 0.25 ) * this.beat() );
			await this.rest( beats );
		} else {
			for ( const at of path ) {
				player.at = at;
				Board.setTokens( now.players , now.turn , seat );
				Board.hop( seat , 0.5 * this.beat() );
				Sound.play( "hop" );
				await this.rest( this.hop );
				if ( run !== Table.run ) return false;
			}
		}
		if ( run !== Table.run ) return false;
		return this.each( [ room ] );
	},

	// After the last move: what the next player's turn changes.
	arrive() {
		const now = Table.shown;
		const next = Table.target;
		const said = Dom.get( "table-status" );
		return this.each( [
			() => {
				if ( now.round === next.round ) return false;
				now.round = next.round;
				Table.renderPrompt();
				return true;
			},
			() => {
				const was = Play.paneText();
				now.log = next.log;
				Play.renderSide();
				return Play.paneText() !== was;
			},
			() => {
				const roll = Dom.get( "table-roll" );
				if ( next.phase === "roll" || roll.hidden ) return false;
				Dom.show( roll , false );
				return true;
			},
			() => {
				const was = said.textContent;
				const turn = now.turn;
				[ "turn" , "phase" , "winners" ].forEach( ( name ) => { now[ name ] = next[ name ]; } );
				this.turned = now.turn !== turn || now.phase === "finished";
				Table.renderPrompt();
				return said.textContent !== was;
			},
			() => {
				if ( !this.turned ) return false;
				this.bar( now.turn );
				return true;
			},
			() => {
				if ( !this.turned ) return false;
				Table.paintTokens();
				return true;
			},
		] );
	},
};
