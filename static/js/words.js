// The game in words: what each line of its log says, and names filled into
// the texts of language.yaml.
const Words = {
	// fill( "log.rolled" , { name , die } ): the text with its {places} filled.
	fill( key , values ) {
		return I18n.get( key ).replace( /\{(\w+)\}/g , ( all , name ) => ( name in values ? String( values[ name ] ) : all ) );
	},

	list( names ) {
		if ( names.length < 2 ) return names.join( "" );
		return names.slice( 0 , -1 ).join( ", " ) + " " + I18n.get( "table.and" ) + " " + names[ names.length - 1 ];
	},

	// One log line for a table with these players.
	line( entry , players ) {
		const args = entry.args || {};
		const who = ( seat ) => ( players[ seat ] ? players[ seat ].name : "" );
		const pair = ( group ) => this.list( Board.spaces.map( ( space , at ) => ( space.group === group ? Board.name( at ) : null ) ).filter( Boolean ) );
		const values = {
			name: entry.seat == null ? "" : who( entry.seat ),
			die: args.die,
			well_name: Board.named( "well" ),
			amount: args.amount,
			space: args.space == null ? "" : Board.name( args.space ),
			to: typeof args.to === "number" ? ( entry.kind === "moved" ? Board.name( args.to ) : who( args.to ) ) : "",
			by: args.by || "",
			was: args.was || "",
			rounds: args.rounds,
			cash: args.cash,
			pair: args.free_stall == null ? "" : pair( args.free_stall ),
			target: args.go_to == null ? "" : Board.name( args.go_to ),
			rival: args.replaced == null ? "" : who( args.replaced ),
			winners: args.winners ? this.list( args.winners.map( who ) ) : "",
		};
		let key = entry.kind;
		if ( key === "moved" && args.carried ) key = "carried";
		if ( key === "paid_rent" && args.double ) key = "paid_double";
		if ( key === "card" ) key = args.go_to == null ? "card_stall" : "card_go";
		if ( key === "free_stall" && args.replaced != null ) key = "free_stall_replaced";
		if ( key === "well" && !args.amount ) key = "well_empty";
		if ( key === "finished" && args.winners && args.winners.length > 1 ) key = "finished_tie";
		return this.fill( "log." + key , values );
	},
};
