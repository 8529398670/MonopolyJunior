// Direct messages, at /messages, and /messages/<user id> for one conversation.
// The list shows your conversations and, under them, everyone else you could
// write to. The server says only that some conversation changed ("direct"), so
// the page asks for its own again.
const Direct = {
	me: null,
	rows: [],
	// The open conversation: the other person's id, and what is loaded of it.
	id: null,
	with: null,
	messages: new Map(),
	more: false,
	readSeq: 0,
	canWrite: false,
	// The message being changed, in place of a new one.
	editing: null,
	// What was typed and not sent, per person.
	drafts: new Map(),

	async init( me ) {
		this.me = me;
		// A view link shows nobody's messages: they are the other person's too.
		if ( me.viewing ) {
			Dom.show( Dom.get( "messages-panel" ) , false );
			return;
		}
		const text = Dom.get( "direct-text" );
		Dom.onSubmit( Dom.get( "direct-form" ) , ( event ) => {
			event.preventDefault();
			return this.send();
		} );
		text.addEventListener( "input" , () => this.grow() );
		text.addEventListener( "keydown" , ( event ) => {
			if ( event.key === "Escape" && this.editing ) {
				event.preventDefault();
				this.stopEditing();
			}
			// On a phone's keyboard Enter is the only way to a new line.
			if ( event.key === "Enter" && !event.shiftKey && !event.isComposing && !window.matchMedia( "(pointer: coarse)" ).matches ) {
				event.preventDefault();
				Dom.get( "direct-form" ).requestSubmit();
			}
		} );
		Dom.get( "direct-edit-cancel" ).addEventListener( "click" , () => this.stopEditing() );
		Dom.get( "direct-search" ).addEventListener( "input" , () => this.renderList() );
		Dom.onPress( Dom.get( "direct-older" ) , () => this.older() );
		window.addEventListener( "nav" , () => this.onNav() );
		window.addEventListener( "people-changed" , () => { this.renderList(); this.renderThread(); } );
		document.addEventListener( "visibilitychange" , () => this.markRead() );
		Dom.get( "direct-log" ).addEventListener( "scroll" , () => this.markRead() );
		Changes.watch( "direct" , { refresh: () => this.refresh() } );
		try {
			this.rows = ( await Api.conversations() ).conversations;
		} catch ( error ) { /* the first change asks again */ }
		this.renderList();
	},

	wanted() {
		const match = Nav.current() === "messages" && window.location.pathname.match( /^\/messages\/(\d+)\/?$/ );
		return match ? Number( match[ 1 ] ) : null;
	},

	onNav() {
		const id = this.wanted();
		if ( id !== this.id ) this.open( id );
		else if ( id ) this.markRead();
	},

	open( id ) {
		const text = Dom.get( "direct-text" );
		if ( this.id && !this.editing ) this.drafts.set( this.id , text.value );
		this.id = id;
		this.with = null;
		this.editing = null;
		this.messages = new Map();
		this.more = false;
		this.readSeq = 0;
		this.canWrite = false;
		text.value = this.drafts.get( id ) || "";
		this.renderList();
		this.renderThread();
		if ( !id ) return;
		// The toast that led here would cover the writing box.
		if ( this.toasted ) bootstrap.Toast.getOrCreateInstance( Dom.get( "toast" ) ).hide();
		this.toasted = false;
		this.load().then( () => {
			if ( this.id !== id ) return;
			this.toEnd();
			this.markRead();
			// Not on a phone, where it would bring the keyboard up over the messages.
			if ( !window.matchMedia( "(pointer: coarse)" ).matches ) text.focus( { preventScroll: true } );
		} );
	},

	// The list, and the open conversation. A new message elsewhere says so.
	async refresh() {
		const before = new Map( this.rows.map( ( row ) => [ row.with.id , row.unread ] ) );
		this.rows = ( await Api.conversations() ).conversations;
		this.renderList();
		if ( this.id ) await this.load();
		const news = this.rows.find( ( row ) => row.unread > ( before.get( row.with.id ) || 0 ) && row.with.id !== this.id );
		// The Messages screen shows it in its list.
		if ( news && Nav.current() !== "messages" ) {
			this.toasted = true;
			Dom.toast( Words.fill( "direct.toast" , { name: news.with.display_name } ) , "ok" , { text: I18n.get( "direct.toast_open" ) , run: () => Nav.go( "/messages/" + news.with.id ) } );
		}
	},

	// Reads the newest messages again, as many as are shown, so an edit or a
	// deletion among them shows too.
	async load() {
		const id = this.id;
		try {
			const out = await Api.conversation( id , { limit: Math.min( 200 , Math.max( 50 , this.messages.size ) ) } );
			if ( this.id !== id ) return;
			const oldest = out.messages.length ? out.messages[ 0 ].seq : 0;
			const known = Math.min( ...this.messages.keys() );
			// Too many arrived at once to join on to what was here.
			if ( this.messages.size && !this.messages.has( oldest ) && oldest > known ) this.messages = new Map();
			if ( !this.messages.size || oldest <= known ) this.more = out.more;
			out.messages.forEach( ( message ) => this.messages.set( message.seq , message ) );
			this.with = out.with;
			this.canWrite = out.can_write;
			this.readSeq = Math.max( this.readSeq , out.read_seq );
			this.renderThread();
			this.markRead();
		} catch ( error ) {
			if ( this.id !== id ) return;
			if ( error.status === 404 ) Nav.go( "/messages" );
			App.showError( error.message );
		}
	},

	async older() {
		const id = this.id;
		const log = Dom.get( "direct-log" );
		try {
			const out = await Api.conversation( id , { before: Math.min( ...this.messages.keys() ) , limit: 50 } );
			if ( this.id !== id ) return;
			out.messages.forEach( ( message ) => this.messages.set( message.seq , message ) );
			this.more = out.more;
			const below = log.scrollHeight - log.scrollTop;
			this.renderThread();
			log.scrollTop = log.scrollHeight - below;
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	newest() { return Math.max( 0 , ...this.messages.keys() ); },

	atEnd() {
		const log = Dom.get( "direct-log" );
		return log.scrollHeight - log.scrollTop - log.clientHeight < 60;
	},

	toEnd() {
		const log = Dom.get( "direct-log" );
		log.scrollTop = log.scrollHeight;
	},

	// Seen once it is on screen and scrolled to. A viewer account may not write,
	// not even that.
	async markRead() {
		const newest = this.newest();
		if ( !this.id || this.wanted() !== this.id || document.hidden || newest <= this.readSeq || !this.atEnd() || this.me.role === "viewer" ) return;
		this.readSeq = newest;
		const row = this.rows.find( ( each ) => each.with.id === this.id );
		if ( row ) row.unread = 0;
		this.renderList();
		try {
			await Api.markConversationRead( this.id , newest );
		} catch ( error ) { /* the next message tries again */ }
	},

	// ---- the list --------------------------------------------------------------

	renderList() {
		const unread = this.rows.reduce( ( sum , row ) => sum + row.unread , 0 );
		const badge = Dom.get( "nav-messages-unread" );
		Dom.text( badge , unread > 99 ? "99+" : unread );
		badge.setAttribute( "aria-label" , Words.fill( "direct.unread" , { count: unread } ) );
		Dom.show( badge , unread > 0 );
		Dom.show( Dom.get( "menu-dot" ) , unread > 0 );

		const typed = Dom.get( "direct-search" ).value.trim().toLowerCase();
		const matches = ( person ) => person.display_name.toLowerCase().includes( typed );
		const rows = this.rows.filter( ( row ) => matches( this.known( row.with ) ) );
		const others = Array.from( Avatar.people.values() ).filter( ( person ) => person.id !== this.me.id && matches( person ) && !this.rows.some( ( row ) => row.with.id === person.id ) );
		const list = [ ...rows.map( ( row ) => this.row( row.with , row ) ) ];
		if ( others.length ) {
			if ( rows.length ) list.push( Dom.el( "h3" , { class: "direct-heading" , text: I18n.get( "direct.others" ) } ) );
			list.push( ...others.slice( 0 , 50 ).map( ( person ) => this.row( person ) ) );
		}
		if ( !list.length ) list.push( Dom.el( "p" , { class: "text-body-secondary small m-2" , text: I18n.get( typed ? "direct.nobody_found" : "direct.nobody" ) } ) );
		// A redraw keeps the keyboard's place.
		const holder = Dom.get( "direct-list" );
		const focused = holder.contains( document.activeElement ) ? document.activeElement.getAttribute( "href" ) : null;
		holder.replaceChildren( ...list );
		const again = focused && holder.querySelector( '[href="' + focused + '"]' );
		if ( again ) again.focus( { preventScroll: true } );
	},

	// The newest name and avatar the page has for someone.
	known( person ) { return Avatar.people.get( person.id ) || person; },

	row( person , row ) {
		const known = this.known( person );
		const on = person.id === this.id;
		let last = "";
		if ( row ) last = row.last_deleted ? I18n.get( "chat.deleted" ) : ( row.last_mine ? Words.fill( "direct.you" , { text: row.last_text } ) : row.last_text );
		return Dom.el( "a" , { class: "direct-person" + ( on ? " is-open" : "" ) , attrs: Object.assign( { href: "/messages/" + person.id } , on ? { "aria-current": "true" } : {} ) , children: [
			Avatar.el( known , "md" ),
			Dom.el( "span" , { class: "min-w-0 flex-grow-1" , children: [
				Dom.el( "span" , { class: "d-block text-truncate fw-semibold" , text: known.display_name } ),
				row && Dom.el( "span" , { class: "d-block text-truncate small text-body-secondary" , text: last } ),
			].filter( Boolean ) } ),
			row && row.unread > 0 && Dom.el( "span" , { class: "unread-badge" , text: row.unread > 99 ? "99+" : row.unread , attrs: { "aria-label": Words.fill( "direct.unread" , { count: row.unread } ) } } ),
		].filter( Boolean ) } );
	},

	// ---- the conversation ------------------------------------------------------

	renderThread() {
		Dom.get( "messages-panel" ).classList.toggle( "has-thread" , Boolean( this.id ) );
		Dom.show( Dom.get( "direct-none" ) , !this.id );
		Dom.show( Dom.get( "direct-thread" ) , Boolean( this.id ) );
		if ( !this.id ) return;
		const other = this.known( this.with || { id: this.id , display_name: "" } );
		Dom.get( "direct-with" ).replaceChildren( ...( other.display_name ? [ Avatar.el( other , "sm" ) , Dom.el( "span" , { class: "text-truncate" , text: other.display_name } ) ] : [] ) );
		const stick = this.atEnd();
		const messages = Array.from( this.messages.values() ).sort( ( a , b ) => a.seq - b.seq );
		Dom.get( "direct-items" ).replaceChildren( ...messages.map( ( message ) => {
			const mine = message.user_id === this.me.id;
			const person = mine ? Avatar.person( this.me.id , this.me.display_name ) : other;
			return Chat.line( message , {
				mine: mine,
				name: person.display_name,
				faces: [ Avatar.el( person , "xs" ) ],
				edit: mine && this.canWrite && ( () => this.edit( message ) ),
				remove: mine && ( () => this.remove( message ) ),
			} );
		} ) );
		Dom.show( Dom.get( "direct-older" ) , this.more );
		Dom.show( Dom.get( "direct-empty" ) , Boolean( this.with ) && messages.length === 0 );
		Dom.show( Dom.get( "direct-form" ) , this.canWrite );
		Dom.show( Dom.get( "direct-closed" ) , Boolean( this.with ) && !this.canWrite );
		Dom.show( Dom.get( "direct-editing" ) , Boolean( this.editing ) );
		this.grow();
		if ( stick ) this.toEnd();
	},

	grow() {
		const text = Dom.get( "direct-text" );
		text.style.height = "auto";
		if ( text.scrollHeight ) text.style.height = Math.min( text.scrollHeight + 2 , 144 ) + "px";
	},

	async send() {
		const box = Dom.get( "direct-text" );
		const text = box.value.trim();
		const id = this.id;
		const editing = this.editing;
		if ( text === "" || !id ) return;
		try {
			const out = await ( editing ? Api.editDirect( id , editing.seq , text ) : Api.sendDirect( id , text ) );
			if ( !editing ) this.drafts.delete( id );
			if ( this.id !== id ) return;
			this.messages.set( out.message.seq , out.message );
			if ( editing ) {
				this.stopEditing();
			} else {
				this.readSeq = Math.max( this.readSeq , out.message.seq );
				box.value = "";
				this.renderThread();
				this.toEnd();
			}
		} catch ( error ) {
			App.showError( error.message );
		}
		box.focus();
	},

	// Changing a message happens in the box it was written in.
	edit( message ) {
		const box = Dom.get( "direct-text" );
		if ( !this.editing ) this.drafts.set( this.id , box.value );
		this.editing = message;
		box.value = message.text;
		this.renderThread();
		box.focus();
	},

	stopEditing() {
		this.editing = null;
		Dom.get( "direct-text" ).value = this.drafts.get( this.id ) || "";
		this.renderThread();
		Dom.get( "direct-text" ).focus();
	},

	async remove( message ) {
		const id = this.id;
		if ( !( await Dom.confirm( I18n.get( "chat.delete_confirm" ) ) ) ) return;
		try {
			const out = await Api.deleteDirect( id , message.seq );
			if ( this.id !== id ) return;
			this.messages.set( out.message.seq , out.message );
			if ( this.editing && this.editing.seq === message.seq ) this.stopEditing();
			else this.renderThread();
		} catch ( error ) {
			App.showError( error.message );
		}
	},
};
