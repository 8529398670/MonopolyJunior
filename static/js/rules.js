// How to play, as a page of pictures. The words are language.yaml's.
const Rules = {
	cards: [
		[ "roll" , () => Art.die( 4 ) ],
		[ "buy" , () => Art.space( "lemonade" ) ],
		[ "rent" , () => Art.picture( "coin" ) ],
		[ "pair" , () => Art.symbol( 6 ) ],
		[ "gate" , () => Art.space( "gate" ) ],
		[ "tram" , () => Art.space( "tram_berry" ) ],
		[ "fees" , () => Art.space( "puddle" ) ],
		[ "card" , () => Art.space( "surprise" ) ],
		[ "end" , () => Art.face( "toad" ) ],
		[ "standard" , () => Art.space( "well" ) ],
	],

	init() {
		Dom.get( "rules-list" ).replaceChildren( ...this.cards.map( ( [ name , picture ] ) => {
			const art = picture();
			if ( name === "pair" ) art.style.color = Art.groups[ 6 ].color;
			return Dom.el( "section" , { class: "card rule rule-" + name , children: [ Dom.el( "div" , { class: "card-body" , children: [
				Dom.el( "div" , { class: "rule-art" , children: [ art ] } ),
				Dom.el( "div" , { children: [
					Dom.el( "h3" , { class: "card-title mb-1" , text: I18n.get( "rules." + name + "_title" ) } ),
					Dom.el( "p" , { class: "mb-0" , text: I18n.get( "rules." + name + "_body" ) } ),
				] } ),
			] } ) ] } );
		} ) );
	},
};
