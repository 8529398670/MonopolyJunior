// How a person is drawn beside their name: an icon or an emoji on a color, a
// picture, or their initials when they have set nothing. At a table the board
// still shows the character they picked for that game (art.js).
//
// Avatar.people holds everyone from /api/people, so any screen can draw anyone
// by id. It is read again when the server says someone changed, and
// "people-changed" goes out on window after.
const Avatar = {
	me: null,
	people: new Map(),
	colors: 12,
	// The same list, in the same order, as models::avatar::ICONS.
	icons: [
		"person-fill" , "emoji-smile-fill" , "star-fill" , "heart-fill" , "lightning-fill" , "fire",
		"tree-fill" , "flower1" , "flower2" , "sun-fill" , "moon-stars-fill" , "cloud-fill",
		"droplet-fill" , "snow" , "gem" , "trophy-fill" , "shield-fill" , "rocket-takeoff-fill",
		"compass-fill" , "hexagon-fill" , "house-fill" , "bank2" , "balloon-fill" , "bug-fill",
		"cup-hot-fill" , "feather" , "egg-fried" , "music-note-beamed" , "palette-fill" , "puzzle-fill",
		"robot" , "flag-fill" , "key-fill" , "hammer" , "tools" , "bicycle",
		"airplane-fill" , "car-front-fill" , "globe-americas" , "award-fill" , "dice-5-fill" , "controller",
		"suit-spade-fill" , "suit-heart-fill" , "suit-club-fill" , "suit-diamond-fill",
	],
	// A few to pick from; any other single emoji can be typed.
	emojis: [
		"🎡" , "🎠" , "🎢" , "🎪" , "🎈" , "🍭" , "🍦" , "🍿" , "🎟️" , "🎲" , "🏆" , "👑",
		"🦊" , "🐻" , "🐸" , "🦉" , "🐙" , "🦄" , "🐝" , "🐢" , "🦋" , "🐱" , "🐶" , "🐰",
		"🌻" , "🌸" , "🍀" , "🌙" , "⭐" , "🌈" , "👻" , "💎",
	],

	async init( me ) {
		this.me = me;
		this.people.set( me.id , { id: me.id , display_name: me.display_name } );
		Changes.watch( "people" , { refresh: () => this.load() } );
		await this.load();
	},

	async load() {
		const fresh = new Map();
		try {
			for ( let offset = 0; offset != null; ) {
				const out = await Api.people( offset );
				out.people.forEach( ( person ) => fresh.set( person.id , person ) );
				offset = out.next;
			}
		} catch ( error ) {
			// Everyone keeps the look they had, or their initials.
			return;
		}
		this.people = fresh;
		this.changed();
	},

	changed() {
		const mine = this.people.get( this.me.id );
		const link = Dom.get( "sidebar-avatar" );
		link.replaceChildren( mine && mine.avatar ? this.el( mine , "sm" ) : Dom.el( "i" , { class: "bi bi-person-circle" } ) );
		window.dispatchEvent( new CustomEvent( "people-changed" ) );
	},

	// The person with this id, or one made from the name the caller has.
	person( id , name ) {
		return this.people.get( id ) || { id: id , display_name: name || "?" };
	},

	initials( name ) {
		const words = String( name || "?" ).trim().split( /\s+/ );
		const letters = words.length > 1 ? [ words[ 0 ] , words[ words.length - 1 ] ] : words;
		return letters.map( ( word ) => Array.from( word )[ 0 ] || "?" ).join( "" ).toUpperCase();
	},

	// size is "sm", "md" or "lg". The name beside it says who it is, so a screen
	// reader skips it.
	el( person , size ) {
		const avatar = person.avatar;
		const classes = "avatar avatar-" + ( size || "md" );
		const attrs = { "aria-hidden": "true" , title: person.display_name };
		if ( avatar && avatar.kind === "image" ) {
			return Dom.el( "span" , { class: classes , attrs: attrs , children: [ Dom.el( "img" , { attrs: { src: avatar.preview || Api.avatarPath( person.id , avatar.image ) , alt: "" , decoding: "async" } } ) ] } );
		}
		const tone = classes + " avatar-color-" + ( avatar ? avatar.color : person.id % this.colors );
		if ( avatar && avatar.kind === "icon" ) return Dom.el( "span" , { class: tone , attrs: attrs , children: [ Dom.el( "i" , { class: "bi bi-" + avatar.icon } ) ] } );
		if ( avatar && avatar.kind === "emoji" ) return Dom.el( "span" , { class: tone + " avatar-emoji" , text: avatar.emoji , attrs: attrs } );
		return Dom.el( "span" , { class: tone + " avatar-initials" , text: this.initials( person.display_name ) , attrs: attrs } );
	},

	of( id , name , size ) { return this.el( this.person( id , name ) , size ); },
};
