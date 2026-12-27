// The chat at a table, in the side panel. What was read is remembered in this
// browser, for the dot on the panel's button.
const Chat = {
	id: null,
	messages: [],

	init() {
		const form = Dom.get( "chat-form" );
		const box = Dom.get( "chat-text" );
		Dom.onSubmit( form , async ( event ) => {
			event.preventDefault();
			const text = box.value.trim();
			if ( text === "" ) return;
			try {
				await Api.gameDo( this.id , "messages" , { text: text } );
				box.value = "";
				await this.load();
				this.toEnd();
			} catch ( error ) {
				App.showError( error.message );
			}
			box.focus();
		} );
		window.addEventListener( "people-changed" , () => { if ( this.id ) this.render(); } );
		Changes.watch( "chat" , { screen: "play" , refresh: () => this.load() } );
	},

	open( id ) {
		if ( this.id === id ) return;
		this.id = id;
		this.messages = [];
		this.render();
		this.load().then( () => this.toEnd() );
	},

	close() { this.id = null; },

	async load() {
		const id = this.id;
		if ( !id ) return;
		try {
			const messages = ( await Api.messages( id ) ).messages;
			if ( this.id !== id ) return;
			this.messages = messages;
			this.render();
			this.seen();
		} catch ( error ) {
			// The table's own load says what is wrong.
		}
	},

	readKey() { return "park.read." + this.id; },

	// Marks everything read while the chat is showing; otherwise shows the dot.
	seen() {
		const last = this.messages.length ? this.messages[ this.messages.length - 1 ].seq : 0;
		let read = 0;
		try {
			read = Number( window.localStorage.getItem( this.readKey() ) ) || 0;
			if ( Play.paneShown( "chat" ) && last > read ) window.localStorage.setItem( this.readKey() , String( last ) );
		} catch ( error ) { /* no storage: only what arrives while open counts */ }
		const fresh = !Play.paneShown( "chat" ) && this.messages.some( ( message ) => message.seq > read && message.user_id !== App.currentUser.id && !message.deleted );
		Dom.show( Dom.get( "play-panel-dot" ) , fresh );
		Dom.show( Dom.get( "play-chat-dot" ) , fresh );
	},

	toEnd() {
		const log = Dom.get( "chat-log" );
		log.scrollTop = log.scrollHeight;
	},

	character( id ) {
		const seat = Play.game && Play.game.seats.find( ( each ) => each.user_id === id );
		return seat ? seat.character : null;
	},

	render() {
		const log = Dom.get( "chat-log" );
		const atEnd = log.scrollHeight - log.scrollTop - log.clientHeight < 40;
		if ( this.messages.length === 0 ) {
			log.replaceChildren( Dom.el( "p" , { class: "text-body-secondary text-center my-4" , text: I18n.get( "chat.empty" ) } ) );
			return;
		}
		log.replaceChildren( ...this.messages.map( ( message ) => this.row( message ) ) );
		if ( atEnd ) this.toEnd();
	},

	row( message ) {
		const mine = message.user_id === App.currentUser.id;
		const character = this.character( message.user_id );
		return this.line( message , {
			mine: mine,
			name: Avatar.person( message.user_id , message.name ).display_name,
			faces: [ Avatar.of( message.user_id , message.name , "xs" ) , character && Art.face( character , "chat-face" ) ].filter( Boolean ),
			edit: mine && ( () => this.edit( message ) ),
			remove: ( mine || App.isAdmin( App.currentUser ) ) && ( () => this.remove( message ) ),
		} );
	},

	// One message, here and in a direct conversation (direct.js). edit and remove
	// are left out when this person may not.
	line( message , { mine , name , faces , edit , remove } ) {
		const head = [
			...faces,
			Dom.el( "strong" , { class: "text-truncate" , text: name } ),
			Dom.el( "span" , { class: "chat-when" , children: [ Dom.when( message.at ) ].concat( message.edited && !message.deleted ? [ document.createTextNode( " · " + I18n.get( "chat.edited" ) ) ] : [] ) } ),
		];
		const actions = message.deleted ? [] : [ edit && this.action( "bi-pencil" , "chat.edit" , edit ) , remove && this.action( "bi-trash" , "chat.delete" , remove ) ].filter( Boolean );
		return Dom.el( "div" , { class: "chat-row" + ( mine ? " is-mine" : "" ) , children: [
			Dom.el( "div" , { class: "chat-head" , children: head.concat( actions.length ? [ Dom.el( "span" , { class: "chat-actions" , children: actions } ) ] : [] ) } ),
			Dom.el( "div" , { class: "chat-text" + ( message.deleted ? " is-gone" : "" ) , text: message.deleted ? I18n.get( "chat.deleted" ) : message.text } ),
		] } );
	},

	action( icon , key , run ) {
		const label = I18n.get( key );
		return Dom.el( "button" , { class: "btn btn-sm btn-link" , attrs: { type: "button" , "aria-label": label , title: label , "data-write": "" } , children: [ Dom.el( "i" , { class: "bi " + icon , attrs: { "aria-hidden": "true" } } ) ] , on: { click: run } } );
	},

	async edit( message ) {
		await Dom.form( {
			title: I18n.get( "chat.edit" ),
			fields: [ { name: "text" , label: I18n.get( "chat.label" ) , value: message.text , required: true , maxLength: 500 } ],
			save: ( values ) => Api.gameDo( this.id , "messages/" + message.seq + "/edit" , { text: values.text } ),
		} );
		await this.load();
	},

	async remove( message ) {
		if ( !( await Dom.confirm( I18n.get( "chat.delete_confirm" ) ) ) ) return;
		try {
			await Api.gameDo( this.id , "messages/" + message.seq + "/delete" );
			await this.load();
		} catch ( error ) {
			App.showError( error.message );
		}
	},
};
