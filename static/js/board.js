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
	// How the board looks (play_settings.js): full, minimal, or minimal with
	// long spaces, deeper than they are wide like a printed board's.
	looks: [ "full" , "minimal" , "minimal_long" ],
	look: "minimal_long",
	// Whether the middle has its picture or drawings.
	hasCenter: true,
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

	// Changes the look; the next draw() starts afresh.
	setLook( look , hasCenter ) {
		if ( this.look === look && this.hasCenter === hasCenter ) return;
		this.look = look;
		this.hasCenter = hasCenter;
		this.svg = null;
	},

	// Whether the middle shows the layout's own picture.
	pictured() { return Boolean( this.layout.center ) && this.hasCenter && !this.minimal(); },

	minimal() { return this.look !== "full"; },

	// How far a space reaches in from the edge, which is also a corner's side.
	depth() { return this.look === "minimal_long" ? 140 : this.cell; },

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
		const minimal = this.minimal();
		const inset = this.depth() - this.cell;
		const n = Art.node.bind( Art );
		const path = "M50 50H" + ( wide - 50 ) + "V" + ( high - 50 ) + "H50Z";
		this.svg = n( "svg" , { viewBox: "0 0 " + wide + " " + high , class: "board" , role: "group" , "aria-label": I18n.get( "table.board_label" ) } , minimal ? [
			// The drawings alone, light, where a square board has them.
			n( "g" , { class: "board-sketch" , transform: "translate(" + inset + " " + inset + ")" } , this.hasCenter ? this.garden( wide - 2 * inset , high - 2 * inset ) : [] ),
		] : [
			...( this.pictured() ? [ this.backdrop( wide , high ) ] : [] ),
			n( "path" , { d: path , class: "board-path-edge" } ),
			n( "path" , { d: path , class: "board-path" } ),
			n( "path" , { d: path , class: "board-path-line" } ),
			...( this.layout.center || !this.hasCenter ? [] : this.garden( wide , high ) ),
		] );
		this.tiles = this.spaces.map( ( space , at ) => this.tile( at , minimal ? this.plainParts( space , at ) : this.fullParts( space , at ) ) );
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

	price( amount , x , y , ink ) {
		const text = Art.node( "text" , { x: x , y: y , class: "tile-price" , fill: ink } );
		text.textContent = Words.fill( "table.price" , { price: amount } );
		return text;
	},

	// Where the pair's color goes on a minimal space: along its inner side,
	// a little wider where the price stands across it. And what that leaves for the picture and the name.
	split( at ) {
		const [ , , wide , high ] = this.area( at );
		const [ column , row ] = this.place( at , this.tall );
		const [ across , down ] = this.size( this.tall );
		const band = row === 0 || row === down - 1 ? 22 : 27;
		if ( row === down - 1 ) return { band: [ 0 , 0 , wide , band ] , rest: [ 0 , band , wide , high - band ] };
		if ( row === 0 ) return { band: [ 0 , high - band , wide , band ] , rest: [ 0 , 0 , wide , high - band ] };
		if ( column === across - 1 ) return { band: [ 0 , 0 , band , high ] , rest: [ band , 0 , wide - band , high ] };
		return { band: [ wide - band , 0 , band , high ] , rest: [ 0 , 0 , wide - band , high ] };
	},

	// What a minimal space leaves free: all of it, or all but its color.
	room( at ) {
		const [ , , wide , high ] = this.area( at );
		return this.spaces[ at ].group == null ? [ 0 , 0 , wide , high ] : this.split( at ).rest;
	},

	// A color, a price, a picture and a name, and nothing else.
	plainParts( space , at ) {
		const n = Art.node.bind( Art );
		const [ , , wide , high ] = this.area( at );
		const group = space.group == null ? null : Art.groups[ space.group ];
		const [ left , top , across , down ] = this.room( at );
		const parts = [ n( "rect" , { x: 0 , y: 0 , width: wide , height: high , class: "tile-ground" } ) ];
		if ( group ) {
			const [ x , y , width , height ] = this.split( at ).band;
			parts.push( n( "rect" , { x: x , y: y , width: width , height: height , fill: group.color , class: "tile-band" } ) );
			parts.push( this.price( space.price , x + width / 2 , y + height / 2 + 5.5 , group.ink ) );
		} else if ( space.price > 0 ) parts.push( this.price( space.price , 17 , 20 , "var(--tile-ink)" ) );
		const lines = this.lines( this.name( at ) );
		const step = 14.5;
		const words = lines.length * step;
		const middle = left + across / 2;
		const named = Math.min( down - 14 - words , across - 14 , 96 );
		const start = top + ( down - named - 3 - words ) / 2;
		const bare = Math.min( across , down , 112 ) - 16;
		const at100 = ( size , y ) => "translate(" + ( middle - size / 2 ) + "px, " + y + "px) scale(" + size / 100 + ")";
		const picture = Art.image( space.image , 100 , { class: "tile-picture" } );
		picture.style.setProperty( "--named" , at100( named , start ) );
		picture.style.setProperty( "--bare" , at100( bare , top + ( down - bare ) / 2 ) );
		parts.push( picture , this.label( lines , middle , start + named + 14 , step ) );
		parts.push( n( "rect" , { x: 3 , y: 3 , width: wide - 6 , height: high - 6 , class: "tile-ring" } ) );
		return parts;
	},

	fullParts( space , at ) {
		const n = Art.node.bind( Art );
		const group = space.group == null ? null : Art.groups[ space.group ];
		const parts = [ n( "rect" , { x: 5 , y: 5 , width: 90 , height: 90 , rx: 18 , class: "tile-ground tile-" + space.kind } ) ];
		if ( group ) {
			parts.push( n( "path" , { d: "M5 29V23A18 18 0 0 1 23 5H77A18 18 0 0 1 95 23V29Z" , fill: group.color } ) );
			parts.push( Art.use( "symbol-" + group.symbol , 14 , 9 , 16 , { color: group.ink } ) );
		}
		if ( space.price > 0 ) {
			parts.push( Art.use( "coin" , group ? 56 : 58 , group ? 8 : 10 , 18 ) );
			parts.push( n( "text" , { x: 78 , y: group ? 24 : 26 , class: "tile-price" , fill: group ? group.ink : "#2c2a24" } ) );
			parts[ parts.length - 1 ].textContent = String( space.price );
		}
		// With the names showing, the picture makes room for one or two lines.
		parts.push( Art.image( space.image , 100 , { class: "tile-picture" + ( group || space.price ? "" : " is-roomy" ) } ) );
		const lines = this.lines( this.name( at ) );
		parts.push( this.label( lines , 50 , lines.length > 1 ? 77 : 85 , 12.5 ) );
		parts.push( n( "rect" , { x: 5 , y: 5 , width: 90 , height: 90 , rx: 18 , class: "tile-ring" } ) );
		return parts;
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

	// The left, top and size of an owner's sign.
	signPlace( at ) {
		if ( !this.minimal() ) return [ 62 , 30 , 34 ];
		const [ left , top , across ] = this.room( at );
		return [ left + across - 35 , top + 3 , 32 ];
	},

	// Who owns each space: a sign with their character in the corner.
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
			this.well = Art.node( "g" , { class: "tile-well" , transform: "translate(" + ( this.area( this.wellAt() )[ 2 ] - this.cell ) + " 0)" } , [ Art.use( "coin" , 58 , 6 , 20 ) , Art.node( "text" , { x: 80 , y: 23 , class: "tile-price" , fill: "#2c2a24" } ) ] );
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
