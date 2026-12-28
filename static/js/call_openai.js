// OpenAI's side of a live call (js/call.js): what its events mean, and how it is
// told to say something. Every provider has the same parts:
//
//   channel          the name of the data channel its events use
//   open( call )     a new call; call.ready() when it can speak
//   say( text )      say this now, in its own words
//   hush()           say nothing more for now
//   receive( event ) one event from the provider, which calls call.words( text )
//                    for the player's words, call.voice( text ) for its own, and
//                    call.end( "dropped" ) when it is over
//   close()          the last thing to send before the line is cut
//
// Moshi would be a third one. It takes no text and no tools, so its say() would
// have to answer false, which has the page's own voice say the line.
const CallOpenAi = {
	channel: "oai-events",
	call: null,

	open( call ) { this.call = call; },

	append( type , content , delegation ) {
		return this.call.send( { type: type , event_id: "e" + Math.random().toString( 36 ).slice( 2 ) , delegation_id: delegation || null , content: content } );
	},

	say( text ) { return this.append( "session.commentary.append" , text ); },

	hush() { this.append( "session.instructions.append" , "Stop speaking now. Stay quiet until the game sends its next line." ); },

	receive( event ) {
		if ( event.type === "session.started" ) this.call.ready();
		if ( event.type === "session.input_transcript.delta" ) this.call.words( event.delta || "" );
		if ( event.type === "session.output_transcript.delta" ) this.call.voice( event.delta || "" );
		// It asks for help with something: there is none, the game has its own way.
		if ( event.type === "session.delegation.created" && event.delegation ) this.append( "session.thinking.append" , "Nothing to look up. The game hears the answers by itself. Stay quiet until its next line." , event.delegation.id );
		if ( event.type === "session.closed" ) this.call.end( "dropped" );
	},

	close() { this.call.send( { type: "session.close" } ); },
};
