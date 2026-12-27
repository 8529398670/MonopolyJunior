// The avatar card on the Account screen: pick an icon, an emoji or a picture,
// see it at once, then save it. A picture is cropped and scaled down here, so
// what is sent is small and always a PNG.
const AvatarPicker = {
	// The side of the picture that is sent. The server keeps it at 128.
	side: 256,
	// What the card shows: { kind, icon, emoji, color, image, preview }.
	draft: null,
	// The chosen picture, scaled, until it is saved.
	blob: null,

	init() {
		const toggle = ( options ) => Dom.el( "button" , Object.assign( options , { attrs: Object.assign( { type: "button" , "aria-pressed": "false" } , options.attrs ) } ) );
		Dom.get( "avatar-icons" ).replaceChildren( ...Avatar.icons.map( ( name ) => toggle( { class: "btn btn-outline-secondary" , attrs: { "data-icon": name , "aria-label": name.replace( /-fill$/ , "" ).replace( /-/g , " " ) } , children: [ Dom.el( "i" , { class: "bi bi-" + name , attrs: { "aria-hidden": "true" } } ) ] , on: { click: () => this.pick( { icon: name } ) } } ) ) );
		Dom.get( "avatar-emojis" ).replaceChildren( ...Avatar.emojis.map( ( emoji ) => toggle( { class: "btn btn-outline-secondary" , text: emoji , attrs: { "data-emoji": emoji } , on: { click: () => this.pick( { emoji: emoji } ) } } ) ) );
		Dom.get( "avatar-colors" ).replaceChildren( ...Array.from( { length: Avatar.colors } , ( _ , color ) => toggle( { class: "avatar-swatch avatar-color-" + color , attrs: { "data-color": String( color ) , "aria-label": Words.fill( "avatar.color" , { number: color + 1 } ) } , on: { click: () => this.pick( { color: color } ) } } ) ) );
		[ "icon" , "emoji" , "image" ].forEach( ( kind ) => Dom.get( "avatar-kind-" + kind ).addEventListener( "click" , () => this.pick( { kind: kind } ) ) );
		Dom.get( "avatar-emoji" ).addEventListener( "input" , ( event ) => this.pick( { emoji: event.target.value.trim() } ) );
		Dom.get( "avatar-file" ).addEventListener( "change" , ( event ) => this.choose( event.target.files[ 0 ] ) );
		Dom.onPress( Dom.get( "avatar-save" ) , () => this.save() );
		Dom.onPress( Dom.get( "avatar-remove" ) , () => this.remove() );
		window.addEventListener( "people-changed" , () => { if ( !this.dirty ) this.reset(); } );
		this.reset();
	},

	mine() { return Avatar.person( Avatar.me.id , Avatar.me.display_name ); },

	reset() {
		const saved = this.mine().avatar;
		this.dirty = false;
		this.blob = null;
		this.draft = Object.assign( { kind: "icon" , icon: Avatar.icons[ 0 ] , emoji: "" , color: Avatar.me.id % Avatar.colors } , saved );
		Dom.get( "avatar-emoji" ).value = this.draft.emoji;
		Dom.get( "avatar-file" ).value = "";
		this.render();
	},

	pick( change ) {
		Object.assign( this.draft , change );
		if ( change.emoji !== undefined && Dom.get( "avatar-emoji" ).value.trim() !== change.emoji ) Dom.get( "avatar-emoji" ).value = change.emoji;
		this.dirty = true;
		this.render();
	},

	ready() {
		const draft = this.draft;
		if ( draft.kind === "image" ) return Boolean( this.blob );
		return draft.kind === "icon" || draft.emoji !== "";
	},

	render() {
		const draft = this.draft;
		const mine = this.mine();
		const shows = draft.kind === "image" ? Boolean( draft.preview || draft.image ) : this.ready();
		// Nothing saved and nothing picked: what others see now, the initials.
		Dom.get( "avatar-preview" ).replaceChildren( Avatar.el( { id: mine.id , display_name: mine.display_name , avatar: ( this.dirty || mine.avatar ) && shows ? draft : null } , "lg" ) );
		[ "icon" , "emoji" , "image" ].forEach( ( kind ) => {
			const on = draft.kind === kind;
			Dom.get( "avatar-kind-" + kind ).classList.toggle( "active" , on );
			Dom.get( "avatar-kind-" + kind ).setAttribute( "aria-pressed" , String( on ) );
			Dom.show( Dom.get( "avatar-part-" + kind ) , on );
		} );
		Dom.show( Dom.get( "avatar-part-color" ) , draft.kind !== "image" );
		[ "icon" , "emoji" , "color" ].forEach( ( name ) => Dom.all( "#avatar-panel [data-" + name + "]" ).forEach( ( button ) => {
			button.setAttribute( "aria-pressed" , String( button.getAttribute( "data-" + name ) === String( draft[ name ] ) ) );
		} ) );
		Dom.get( "avatar-save" ).disabled = !this.dirty || !this.ready();
		Dom.show( Dom.get( "avatar-remove" ) , Boolean( mine.avatar ) );
	},

	async choose( file ) {
		if ( !file ) return;
		let canvas;
		try {
			canvas = await this.square( file );
		} catch ( error ) {
			Dom.get( "avatar-file" ).value = "";
			App.showError( I18n.get( "avatar.not_picture" ) );
			return;
		}
		this.blob = await new Promise( ( resolve ) => canvas.toBlob( resolve , "image/png" ) );
		// The page may show data: pictures but not blob: ones (http/headers.rs).
		this.pick( { kind: "image" , preview: canvas.toDataURL( "image/png" ) } );
	},

	// The middle of the picture as a square. Rejects when it is not a picture.
	async square( file ) {
		const image = await createImageBitmap( file );
		const side = Math.min( image.width , image.height );
		const canvas = document.createElement( "canvas" );
		canvas.width = canvas.height = Math.min( side , this.side );
		const context = canvas.getContext( "2d" );
		context.imageSmoothingQuality = "high";
		context.drawImage( image , ( image.width - side ) / 2 , ( image.height - side ) / 2 , side , side , 0 , 0 , canvas.width , canvas.height );
		image.close();
		return canvas;
	},

	async save() {
		const draft = this.draft;
		try {
			const body = { kind: draft.kind , color: draft.color };
			body[ draft.kind ] = draft[ draft.kind ];
			this.saved( await ( draft.kind === "image" ? Api.uploadAvatar( this.blob ) : Api.setAvatar( body ) ) , "avatar.saved" );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	async remove() {
		if ( !( await Dom.confirm( I18n.get( "avatar.remove_confirm" ) ) ) ) return;
		try {
			this.saved( await Api.clearAvatar() , "avatar.removed" );
		} catch ( error ) {
			App.showError( error.message );
		}
	},

	saved( out , toast ) {
		Avatar.people.set( out.person.id , out.person );
		this.dirty = false;
		Avatar.changed();
		Dom.toast( I18n.get( toast ) );
	},
};
