// The park: its spaces along a path around a lawn, as one SVG. Its layout
// (layouts/*.yaml) says how long it is. It lies on a wide table and stands on a
// tall one, and walks clockwise from the gate in the bottom right corner either way.
//
// Board draws what it is told and knows no rules: Table (table.js) says who
// owns what and who stands where, and animates.
const Board = {
	cell: 100,
	// Every park by its id, as get_board has it, and the one being played in.
	parks: null,
	park: null,
	layout: null,
	spaces: null,
	tall: null,
	svg: null,
	// How the board looks, each part by itself (play_settings.js).
	look: null,
	lookKey: "",
	// The <g> of each space, owner sign and token.
	tiles: [],
	signs: [],
	tokens: [],
	// Called with a space's number when it is pressed.
	onPress: null,

	async init() {
		if ( this.parks ) return;
		const ids = ( await Api.boards() ).boards.map( ( board ) => board.id );
		const boards = await Promise.all( ids.map( ( id ) => Api.board( id ) ) );
		this.parks = Object.fromEntries( ids.map( ( id , index ) => [ id , boards[ index ] ] ) );
	},

	// Changes to another park; the next draw() starts afresh.
	use( park ) {
		if ( this.park === park ) return;
		this.park = park;
		this.layout = this.parks[ park ];
		this.spaces = this.layout.spaces;
		this.svg = null;
	},

	// Changes the look; the next draw() starts afresh when that shows on the board.
	setLook( look ) {
		const key = [ "shape" , "edges" , "band" , "ground" , "middle" , "property_pictures" , "other_pictures" , "prices" , "coins" , "symbols" , "tints" ].map( ( name ) => look[ name ] ).join( "|" );
		this.look = Object.assign( {} , look );
		if ( this.lookKey === key ) return;
		this.lookKey = key;
		this.svg = null;
	},

	// Whether the middle shows the layout's own picture.
	pictured() { return Boolean( this.layout.center ) && this.look.middle === "picture"; },

	// How far a space reaches in from the edge, which is also a corner's side.
	depth() { return this.look.shape === "long" ? 140 : this.cell; },

	// How wide and high it is as drawn.
	extent( tall ) { return this.size( tall ).map( ( count ) => ( count - 2 ) * this.cell + 2 * this.depth() ); },

	// Where a space is drawn: left, top, width and height.
	area( at ) {
		const size = this.size( this.tall );
		const depth = this.depth();
		const spans = this.place( at , this.tall ).map( ( index , axis ) => [ index === 0 ? 0 : depth + ( index - 1 ) * this.cell , index === 0 || index === size[ axis ] - 1 ? depth : this.cell ] );
		return [ spans[ 0 ][ 0 ] , spans[ 1 ][ 0 ] , spans[ 0 ][ 1 ] , spans[ 1 ][ 1 ] ];
	},

	// How many spaces wide and high it is.
	size( tall ) {
		const long = this.layout.columns;
		const short = this.spaces.length / 2 + 2 - long;
		return tall ? [ short , long ] : [ long , short ];
	},

	wellAt() { return this.spaces.findIndex( ( space ) => space.kind === "well" ); },

	name( at ) { return this.spaces[ at ] ? this.spaces[ at ].name : ""; },

	// The first space of a kind there is only one of.
	named( kind ) { return this.name( this.spaces.findIndex( ( space ) => space.kind === kind ) ); },

	// The column and row of a space.
	place( at , tall ) {
		const [ across , down ] = this.size( tall );
		if ( at < across ) return [ across - 1 - at , down - 1 ];
		if ( at < across + down - 1 ) return [ 0 , across + down - 2 - at ];
		if ( at < 2 * across + down - 2 ) return [ at - across - down + 2 , 0 ];
		return [ across - 1 , at - 2 * across - down + 3 ];
	},

	center( at ) {
		const [ x , y , wide , high ] = this.area( at );
		return [ x + wide / 2 , y + high / 2 ];
	},

	draw( holder , tall ) {
		if ( this.svg && this.tall === tall ) return;
		this.tall = tall;
		const [ wide , high ] = this.extent( tall );
		const depth = this.depth();
		const inset = depth - this.cell;
		const n = Art.node.bind( Art );
		const half = depth / 2;
		const path = "M" + half + " " + half + "H" + ( wide - half ) + "V" + ( high - half ) + "H" + half + "Z";
		// The middle is drawn where a square board has it.
		const middle = this.look.middle === "empty" ? [] : this.pictured() ? [ this.backdrop( wide - 2 * inset , high - 2 * inset ) ] : this.garden( wide - 2 * inset , high - 2 * inset );
		this.svg = n( "svg" , { viewBox: "0 0 " + wide + " " + high , class: "board" , role: "group" , "aria-label": I18n.get( "table.board_label" ) } , [
			n( "g" , { class: this.look.middle === "sketch" ? "board-sketch" : "" , transform: "translate(" + inset + " " + inset + ")" } , middle ),
			...( this.look.ground === "colorful" ? [
				n( "path" , { d: path , class: "board-path-edge" , "stroke-width": depth } ),
				n( "path" , { d: path , class: "board-path" , "stroke-width": depth - 10 } ),
				n( "path" , { d: path , class: "board-path-line" } ),
			] : [] ),
		] );
		this.tiles = this.spaces.map( ( space , at ) => this.tile( at , this.parts( space , at ) ) );
		this.tiles.forEach( ( tile ) => this.svg.appendChild( tile ) );
		this.signs = this.spaces.map( () => null );
		this.tokens = [];
		this.layer = n( "g" , { class: "board-tokens" } );
		this.svg.appendChild( this.layer );
		holder.replaceChildren( this.svg );
	},

	// The layout's own picture, over the whole lawn.
	backdrop( wide , high ) {
		return Art.node( "image" , { href: ( this.tall && this.layout.center_tall ) || this.layout.center , x: 95 , y: 95 , width: wide - 190 , height: high - 190 , preserveAspectRatio: "xMidYMid slice" } );
	},

	// What stands in the four corners of the lawn, clear of the middle.
	garden( wide , high ) {
		const right = wide - 100;
		const low = high - 100;
		if ( this.layout.scenery === "fairground" ) return this.fairground( right , low );
		return [
			[ "tree" , 112 , 108 , 92 ] , [ "flowers" , 198 , 122 , 46 ] , [ "bush" , 116 , 196 , 58 ],
			[ "tree" , right - 104 , 108 , 92 ] , [ "bush" , right - 164 , 116 , 58 ],
			[ "pond" , 108 , low - 108 , 118 ] , [ "flowers" , 116 , low - 152 , 46 ],
			[ "tree" , right - 98 , low - 100 , 88 ] , [ "flowers" , right - 148 , low - 58 , 46 ] , [ "bush" , right - 68 , low - 160 , 56 ],
		].map( ( [ name , x , y , size ] ) => Art.use( "garden-" + name , x , y , size ) );
	},

	fairground( right , low ) {
		const n = Art.node.bind( Art );
		const bulbs = [];
		const colors = [ "#ffd34d" , "#ff8f7a" , "#8fe3d0" , "#f6a8d8" ];
		// A string of lights along the top of the lawn.
		const count = Math.round( ( right - 130 ) / 46 );
		for ( let index = 0; index <= count; index += 1 ) {
			const part = index / count;
			bulbs.push( n( "circle" , { cx: 115 + ( right - 130 ) * part , cy: 112 + 26 * 4 * part * ( 1 - part ) , r: 5 , fill: colors[ index % 4 ] } ) );
		}
		const middle = ( 115 + right - 15 ) / 2;
		return [
			n( "path" , { d: "M115 112Q" + middle + " 164 " + ( right - 15 ) + " 112" , class: "board-string" } ),
			...bulbs,
			...[
				[ "wheel" , 108 , 128 , 122 ] , [ "balloons" , right - 104 , 128 , 92 ],
				[ "bigtop" , 106 , low - 126 , 122 ] , [ "lamp" , 224 , low - 92 , 84 ],
				[ "fountain" , right - 116 , low - 112 , 108 ] , [ "lamp" , right - 176 , low - 92 , 84 ],
			].map( ( [ name , x , y , size ] ) => Art.use( "garden-" + name , x , y , size ) ),
		];
	},

	// A name on one line or two, broken after a space or a hyphen where the
	// longer line comes out shortest.
	lines( name ) {
		const breaks = [ ...name.matchAll( /[ -]/g ) ].map( ( found ) => [ name.slice( 0 , found.index + 1 ).trim() , name.slice( found.index + 1 ) ] );
		const longest = ( pair ) => Math.max( ...pair.map( ( line ) => line.length ) );
		return breaks.reduce( ( best , pair ) => ( !best || longest( pair ) < longest( best ) ? pair : best ) , null ) || [ name ];
	},

	label( lines , x , y , step ) {
		const label = Art.node( "text" , { x: x , y: y , class: "tile-name" } );
		lines.forEach( ( text , index ) => {
			const line = Art.node( "tspan" , { x: x , dy: index === 0 ? 0 : step } );
			line.textContent = text;
			label.appendChild( line );
		} );
		return label;
	},

	// A price centered on x, with a coin before it.
	price( amount , x , baseline ) {
		const words = Words.fill( this.look.coins ? "table.price_coin" : "table.price" , { price: amount } );
		const coin = this.look.coins ? 14 : 0;
		const aside = coin ? coin / 2 + 1 : 0;
		const text = Art.node( "text" , { x: x + aside , y: baseline , class: "tile-price" , fill: "var(--tile-ink)" } );
		text.textContent = words;
		return coin ? [ Art.use( "coin" , x + aside - words.length * 4 - 2 - coin , baseline - 12 , coin ) , text ] : [ text ];
	},

	// Whether a space says what it costs.
	priced( space ) { return space.price > 0 && this.look.prices; },

	// The height kept free along the bottom of a space for its last line: its
	// price, the money in the well or, only where names show, a tram's "Roll Again".
	foot( space , named ) {
		if ( this.priced( space ) || space.kind === "well" ) return named ? 17 : 24;
		return named && space.kind === "tram" ? 15 : 0;
	},

	// Where the last line of a space stands: its middle and its baseline.
	footAt( at ) {
		const [ left , top , across , down ] = this.room( at );
		return [ left + across / 2 , top + down - ( this.look.shape === "square" ? 5 : 8 ) ];
	},

	// The last line of a space. The well's is drawn by setWell.
	footer( space , at , pictured ) {
		const [ x , y ] = this.footAt( at );
		if ( this.priced( space ) ) return this.price( space.price , x , y );
		if ( space.kind !== "tram" ) return [];
		const label = this.label( [ I18n.get( "table.tram_space" ) ] , x , y , 0 );
		if ( !pictured ) label.classList.add( "is-alone" );
		return [ label ];
	},

	// A space without the gap around a round one.
	body( at ) {
		const [ , , wide , high ] = this.area( at );
		const gap = this.look.edges === "rounded" ? 5 : 0;
		return [ gap , gap , wide - 2 * gap , high - 2 * gap ];
	},

	// Where the pair's color goes, deep enough for the owner's sign, and what
	// that leaves for the name, the picture and the price.
	split( at ) {
		const [ x , y , wide , high ] = this.body( at );
		const [ column , row ] = this.place( at , this.tall );
		const [ across , down ] = this.size( this.tall );
		const deep = this.look.shape === "square" ? 24 : 30;
		if ( this.look.band === "top" || row === down - 1 ) return { band: [ x , y , wide , deep ] , rest: [ x , y + deep , wide , high - deep ] };
		if ( row === 0 ) return { band: [ x , y + high - deep , wide , deep ] , rest: [ x , y , wide , high - deep ] };
		if ( column === across - 1 ) return { band: [ x , y , deep , high ] , rest: [ x + deep , y , wide - deep , high ] };
		return { band: [ x + wide - deep , y , deep , high ] , rest: [ x , y , wide - deep , high ] };
	},

	// What a space leaves free: all of it, or all but its color.
	room( at ) { return this.spaces[ at ].group == null ? this.body( at ) : this.split( at ).rest; },

	// The pair's color, with its symbol at one end. The middle is for the owner's sign.
	band( space , at ) {
		const n = Art.node.bind( Art );
		const group = Art.groups[ space.group ];
		const [ x , y , wide , high ] = this.split( at ).band;
		const stands = high > wide;
		const parts = [ n( "rect" , { x: x , y: y , width: wide , height: high , fill: group.color , class: "tile-band" , "clip-path": this.look.edges === "rounded" ? "url(#" + this.clip( at ) + ")" : "none" } ) ];
		if ( this.look.symbols ) parts.push( Art.use( "symbol-" + group.symbol , stands ? x + wide / 2 - 8 : x + 8 , stands ? y + 8 : y + high / 2 - 8 , 16 , { color: group.ink } ) );
		return parts;
	},

	// The id of a clip in the shape of a round space. A strip is cut to it.
	clip( at ) { return "tile-clip-" + this.body( at ).slice( 2 ).join( "-" ); },

	parts( space , at ) {
		const n = Art.node.bind( Art );
		const look = this.look;
		const [ x , y , wide , high ] = this.body( at );
		const pictured = space.group != null ? look.property_pictures : look.other_pictures;
		const round = look.edges === "rounded" ? 18 : 0;
		const parts = [ n( "rect" , { x: x , y: y , width: wide , height: high , rx: round , class: "tile-ground" + ( look.tints ? " tile-" + space.kind : "" ) } ) ];
		if ( round ) parts.push( n( "clipPath" , { id: this.clip( at ) } , [ n( "rect" , { x: x , y: y , width: wide , height: high , rx: round } ) ] ) );
		if ( space.group != null ) parts.push( ...this.band( space , at ) );
		parts.push( ...( pictured ? this.pictureAndName( space , at ) : [ this.nameAlone( at ) ] ) );
		parts.push( ...this.footer( space , at , pictured ) );
		parts.push( n( "rect" , { x: x + 3 , y: y + 3 , width: wide - 6 , height: high - 6 , rx: Math.max( 0 , round - 3 ) , class: "tile-ring" } ) );
		return parts;
	},

	// The name at the top, the last line at the bottom and the picture between them.
	pictureAndName( space , at ) {
		const [ left , top , across , down ] = this.room( at );
		const lines = this.lines( this.name( at ) );
		const step = 13;
		const middle = left + across / 2;
		const edge = this.look.shape === "square" ? 3 : 7;
		const above = edge + lines.length * step + 3;
		const free = down - above - edge - this.foot( space , true );
		const named = Math.min( free , across - 14 , 96 );
		const open = down - this.foot( space , false );
		const bare = Math.min( across , open , 112 ) - 12;
		const at100 = ( size , y ) => "translate(" + ( middle - size / 2 ) + "px, " + y + "px) scale(" + size / 100 + ")";
		const picture = Art.image( space.image , 100 , { class: "tile-picture" } );
		picture.style.setProperty( "--named" , at100( named , top + above + ( free - named ) / 2 ) );
		picture.style.setProperty( "--bare" , at100( bare , top + ( open - bare ) / 2 ) );
		return [ picture , this.label( lines , middle , top + edge + 10 , step ) ];
	},

	// Without a picture the name has the space above the last line to itself.
	nameAlone( at ) {
		const [ left , top , across , all ] = this.room( at );
		const down = all - this.foot( this.spaces[ at ] , true );
		const lines = this.lines( this.name( at ) );
		const size = Math.min( 18 , down / ( 1.2 * lines.length ) , ( across - 8 ) / ( 0.6 * Math.max( ...lines.map( ( line ) => line.length ) ) ) );
		const step = size * 1.15;
		const label = this.label( lines , left + across / 2 , top + down / 2 - ( lines.length - 1 ) * step / 2 + size * 0.35 , step );
		label.classList.add( "is-alone" );
		label.style.fontSize = size + "px";
		return label;
	},

	tile( at , parts ) {
		const [ x , y ] = this.area( at );
		const tile = Art.node( "g" , { class: "tile" , transform: "translate(" + x + " " + y + ")" , role: "button" , tabindex: at === 0 ? 0 : -1 , "data-at": at } , parts );
		tile.addEventListener( "click" , () => this.onPress && this.onPress( at ) );
		tile.addEventListener( "keydown" , ( event ) => this.key( event , at ) );
		return tile;
	},

	// Tab reaches the board once; the arrows walk along the path.
	key( event , at ) {
		if ( event.key === "Enter" || event.key === " " ) {
			event.preventDefault();
			event.stopPropagation();
			if ( this.onPress ) this.onPress( at );
			return;
		}
		const by = { ArrowLeft: 1 , ArrowUp: 1 , ArrowRight: -1 , ArrowDown: -1 }[ event.key ];
		if ( !by ) return;
		event.preventDefault();
		this.focus( ( at + by + this.spaces.length ) % this.spaces.length );
	},

	focus( at ) {
		this.tiles.forEach( ( tile , index ) => tile.setAttribute( "tabindex" , index === at ? 0 : -1 ) );
		this.tiles[ at ].focus();
	},

	// The left, top and size of an owner's sign: in the middle of the pair's color.
	signPlace( at ) {
		const [ x , y , wide , high ] = this.split( at ).band;
		const size = Math.min( wide , high ) - 2;
		return [ x + ( wide - size ) / 2 , y + ( high - size ) / 2 , size ];
	},

	// Who owns each space: a sign with their character on the color.
	setOwners( owners , players ) {
		owners.forEach( ( owner , at ) => {
			const now = owner == null ? null : players[ owner ].character;
			const space = this.spaces[ at ];
			// A game from before its layout changed.
			if ( !space ) return;
			const label = [ this.name( at ) ];
			if ( space.price > 0 ) label.push( Words.fill( "table.costs" , { price: space.price } ) );
			if ( owner != null ) label.push( Words.fill( "table.owned_by" , { name: players[ owner ].name } ) );
			this.tiles[ at ].setAttribute( "aria-label" , label.join( ", " ) );
			const shown = this.signs[ at ];
			if ( ( shown ? shown.getAttribute( "data-who" ) : null ) === now ) return;
			if ( shown ) shown.remove();
			this.signs[ at ] = null;
			if ( !now ) return;
			const sign = Art.node( "g" , { class: "tile-sign" , "data-who": now } , Art.badge( now , ...this.signPlace( at ) ) );
			this.tiles[ at ].appendChild( sign );
			this.signs[ at ] = sign;
		} );
		// A pair with one owner charges double, and glows for it.
		this.spaces.forEach( ( space , at ) => {
			const pair = space.group == null ? [] : owners.filter( ( owner , other ) => this.spaces[ other ] && this.spaces[ other ].group === space.group );
			this.tiles[ at ].classList.toggle( "is-pair" , pair.length === 2 && pair[ 0 ] != null && pair[ 0 ] === pair[ 1 ] );
		} );
	},

	// The money waiting in the well, on its space; null where the rules keep none.
	setWell( amount ) {
		if ( amount == null ) {
			if ( this.well ) this.well.remove();
			this.well = null;
			return;
		}
		const tile = this.tiles[ this.wellAt() ];
		if ( !this.well || this.well.parentNode !== tile ) {
			this.well = Art.node( "g" , { class: "tile-well" , transform: "translate(" + this.footAt( this.wellAt() ).join( " " ) + ")" } , [ Art.use( "coin" , -17 , -13 , 16 ) , Art.node( "text" , { x: 2 , y: 0 , class: "tile-price" , fill: "#2c2a24" } ) ] );
			tile.appendChild( this.well );
		}
		this.well.lastChild.textContent = String( amount );
	},

	setChoices( choices ) {
		this.tiles.forEach( ( tile , at ) => {
			tile.classList.toggle( "is-choice" , choices.includes( at ) );
			tile.classList.toggle( "is-dim" , choices.length > 0 && !choices.includes( at ) );
		} );
	},

	// Everyone's place, spread out where several share a space.
	setTokens( players , turn ) {
		while ( this.tokens.length > players.length ) this.tokens.pop().remove();
		players.forEach( ( player , seat ) => {
			let token = this.tokens[ seat ];
			if ( token && token.getAttribute( "data-who" ) !== player.character ) {
				token.remove();
				token = null;
			}
			if ( !token ) {
				token = Art.node( "g" , { class: "token" , "data-who": player.character } , [
					Art.node( "g" , { class: "token-body" } , [
						Art.node( "ellipse" , { cx: 0 , cy: 25 , rx: 18 , ry: 5 , class: "token-shadow" } ),
						...Art.badge( player.character , -25 , -25 , 50 ),
						Art.node( "circle" , { cx: 0 , cy: 0 , r: 25 , class: "token-ring" } ),
					] ),
				] );
				this.tokens[ seat ] = token;
				this.layer.appendChild( token );
			}
			const here = players.map( ( other , index ) => index ).filter( ( index ) => players[ index ].at === player.at );
			const spread = here.length === 1 ? [ 0 , 12 ] : [ [ -22 , 0 ] , [ 22 , 14 ] , [ -20 , 30 ] , [ 22 , -14 ] ][ here.indexOf( seat ) ];
			const [ x , y ] = this.center( player.at );
			token.style.transform = "translate(" + ( x + spread[ 0 ] ) + "px, " + ( y + spread[ 1 ] ) + "px)" + ( here.length > 1 ? " scale(0.8)" : "" );
			token.classList.toggle( "is-turn" , seat === turn );
		} );
		if ( turn != null && this.tokens[ turn ] && this.layer.lastChild !== this.tokens[ turn ] ) this.layer.appendChild( this.tokens[ turn ] );
	},

	hop( seat , duration ) {
		const body = this.tokens[ seat ] && this.tokens[ seat ].firstChild;
		if ( !body || !body.animate ) return;
		body.animate( [ { transform: "translateY(0)" } , { transform: "translateY(-26px)" } , { transform: "translateY(0)" } ] , { duration: duration , easing: "ease-in-out" } );
	},

	flash( at ) {
		const tile = this.tiles[ at ];
		tile.classList.remove( "is-hit" );
		tile.getBoundingClientRect();
		tile.classList.add( "is-hit" );
	},

	box( at ) { return this.tiles[ at ].getBoundingClientRect(); },
};
