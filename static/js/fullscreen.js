// The button at the right end of the top bar that gives the app the whole
// screen. A browser that cannot do that for a page (an iPhone's) has no button.
const Fullscreen = {
	init() {
		const root = document.documentElement;
		if ( !document.fullscreenEnabled && !document.webkitFullscreenEnabled ) return;
		const button = Dom.get( "fullscreen-toggle" );
		button.addEventListener( "click" , () => this.toggle( root ) );
		[ "fullscreenchange" , "webkitfullscreenchange" ].forEach( ( name ) => document.addEventListener( name , () => this.render( button ) ) );
		this.render( button );
		Dom.show( button , true );
	},

	on() { return !!( document.fullscreenElement || document.webkitFullscreenElement ); },

	// Older Safari has only the names with a prefix, which return no promise.
	async toggle( root ) {
		try {
			if ( this.on() ) await ( document.exitFullscreen || document.webkitExitFullscreen ).call( document );
			else await ( root.requestFullscreen || root.webkitRequestFullscreen ).call( root );
		} catch ( error ) { /* the browser said no: nothing changes */ }
	},

	// Escape leaves it too, so the button follows the browser and not the click.
	render( button ) {
		const text = I18n.get( this.on() ? "nav.fullscreen_exit" : "nav.fullscreen" );
		button.setAttribute( "aria-label" , text );
		button.title = text;
		button.firstElementChild.className = "bi " + ( this.on() ? "bi-fullscreen-exit" : "bi-fullscreen" );
	},
};
