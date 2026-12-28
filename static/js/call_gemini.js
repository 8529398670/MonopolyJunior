// Gemini's side of a live call. The parts are the ones js/call_openai.js names.
//
// Gemini takes no text while a call runs. So it calls our tool what_now over and
// over: each time the answer is the next line to say, or after a while no line.
// When it does not ask in time, js/call.js has the page's own voice say the line.
const CallGemini = {
	channel: "events",
	call: null,
	// How long one tool call may wait: Gemini gives up on a slow tool.
	waitMs: 9000,
	asking: null,
	line: "",
	sources: {},

	open( call ) {
		this.call = call;
		this.line = "";
		this.sources = {};
		this.drop();
	},

	drop() {
		if ( this.asking ) window.clearTimeout( this.asking.timer );
		this.asking = null;
	},

	answer( line ) {
		const asking = this.asking;
		this.drop();
		return this.call.send( { event_type: "function_result" , call_id: asking.id , name: "what_now" , is_error: false , result: { line: line } } );
	},

	say( text ) {
		if ( this.asking ) return this.answer( text );
		this.line = text;
		return true;
	},

	// A line that was not fetched is out of date.
	hush() { this.line = ""; },

	receive( event ) {
		const type = event.event_type;
		// There is no event for the start: the open line is it.
		if ( type === "function_call" ) this.asked( event );
		if ( type === "output.transcript.start" ) this.sources[ event.transcript_id ] = event.source;
		if ( type === "output.transcript.delta" && event.transcription_type !== "interim" ) {
			if ( ( event.source || this.sources[ event.transcript_id ] ) === "user" ) this.call.words( event.text || "" );
			else this.call.voice( event.text || "" );
		}
		if ( type === "output.transcript.stop" ) delete this.sources[ event.transcript_id ];
		if ( type === "interaction.completed" || type === "interaction.requires_reconnection" ) this.call.end( "dropped" );
	},

	asked( event ) {
		if ( event.name !== "what_now" ) {
			this.call.send( { event_type: "function_result" , call_id: event.call_id , name: event.name , is_error: true , result: {} } );
			return;
		}
		if ( this.asking ) this.answer( "" );
		this.asking = { id: event.call_id , timer: window.setTimeout( () => this.answer( "" ) , this.waitMs ) };
		const line = this.line;
		this.line = "";
		if ( line ) this.answer( line );
	},

	close() {
		this.drop();
		this.call.send( { event_type: "interaction.complete" } );
	},
};
