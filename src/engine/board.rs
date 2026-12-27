//! The parks as data: their spaces in walking order, and their surprise cards.
//!
//! The words for each `id` are in config/language.yaml, and its picture in
//! static/js/art.js.

use macros::schema;

/// The parks a table can be played in.
#[schema( name = "GamePark" )]
#[derive( Default )]
pub enum Park {
	/// 30 spaces and 7 pairs. Games stored before there was a choice are here.
	#[default]
	Clover,
	/// Amusement Park: 32 spaces and 8 pairs. New tables open here.
	Amusement,
}

/// The printed rules a table plays by.
#[schema( name = "GameRules" )]
#[derive( Default )]
pub enum Rules {
	/// The 1990 sheet: shows and the puddle fill the well, and a player who
	/// cannot afford a stall is out of money. Games stored before there was a
	/// choice play by it.
	#[default]
	Classic,
	/// The 2006 sheet: shows and the puddle pay the bank, the well is a resting
	/// place, and a stall one cannot afford is left alone. New tables use it.
	Standard,
}

/// What happens on a space.
#[derive( Debug , Clone , Copy , PartialEq , Eq )]
pub enum Kind {
	/// Where everyone starts; passing it pays pocket money.
	Gate,
	/// A stall to own. The two stalls of a group are a pair.
	Stall { group: u8 , price: u32 },
	/// Roll again.
	Tram,
	/// Costs `SHOW_PRICE`: to the bank, or into the well in the classic rules.
	Show,
	/// Nothing happens.
	Meadow,
	/// Costs `PUDDLE_PRICE`, paid like a show, and sends you to the meadow.
	Puddle,
	/// Nothing happens. In the classic rules, whoever lands here takes what is in it.
	Well,
	/// Draw a card.
	Surprise,
}

#[derive( Debug , Clone , Copy )]
pub struct Space {
	pub id: &'static str,
	pub kind: Kind,
}

/// A surprise card.
#[derive( Debug , Clone , Copy , PartialEq , Eq )]
pub enum Card {
	/// Put up a stall for free in this group.
	FreeStall( u8 ),
	/// Go to this space and do what it says.
	GoTo( usize ),
}

pub const START_MONEY: u32 = 31;
pub const POCKET_MONEY: u32 = 2;
pub const SHOW_PRICE: u32 = 2;
pub const PUDDLE_PRICE: u32 = 3;

/// Signs each player may put up.
pub const fn signs_for( players: usize ) -> u32 {
	if players == 2 { 12 } else { 10 }
}

const fn stall( id: &'static str , group: u8 , price: u32 ) -> Space {
	Space { id , kind: Kind::Stall { group , price } }
}

const fn other( id: &'static str , kind: Kind ) -> Space {
	Space { id , kind }
}

const CLOVER_SPACES: [ Space; 30 ] = [
	other( "gate" , Kind::Gate ),
	stall( "lemonade" , 0 , 1 ),
	other( "surprise" , Kind::Surprise ),
	stall( "pinwheel" , 0 , 1 ),
	other( "tram_acorn" , Kind::Tram ),
	stall( "frog" , 1 , 2 ),
	stall( "bubble" , 1 , 2 ),
	other( "surprise" , Kind::Surprise ),
	other( "lantern" , Kind::Show ),
	other( "meadow" , Kind::Meadow ),
	stall( "mirror" , 2 , 2 ),
	other( "surprise" , Kind::Surprise ),
	stall( "snail" , 2 , 2 ),
	other( "tram_berry" , Kind::Tram ),
	stall( "treehouse" , 3 , 3 ),
	other( "well" , Kind::Well ),
	stall( "trampoline" , 3 , 3 ),
	other( "surprise" , Kind::Surprise ),
	stall( "canoe" , 4 , 3 ),
	stall( "echo" , 4 , 3 ),
	other( "tram_clover" , Kind::Tram ),
	stall( "swings" , 5 , 4 ),
	other( "robots" , Kind::Show ),
	stall( "rocket" , 5 , 4 ),
	other( "puddle" , Kind::Puddle ),
	other( "surprise" , Kind::Surprise ),
	stall( "comet" , 6 , 5 ),
	other( "tram_daisy" , Kind::Tram ),
	other( "surprise" , Kind::Surprise ),
	stall( "volcano" , 6 , 5 ),
];

/// Two free stalls for each group, and ten trips.
const CLOVER_CARDS: [ Card; 24 ] = [
	Card::FreeStall( 0 ),
	Card::FreeStall( 0 ),
	Card::FreeStall( 1 ),
	Card::FreeStall( 1 ),
	Card::FreeStall( 2 ),
	Card::FreeStall( 2 ),
	Card::FreeStall( 3 ),
	Card::FreeStall( 3 ),
	Card::FreeStall( 4 ),
	Card::FreeStall( 4 ),
	Card::FreeStall( 5 ),
	Card::FreeStall( 5 ),
	Card::FreeStall( 6 ),
	Card::FreeStall( 6 ),
	Card::GoTo( 0 ),
	Card::GoTo( 4 ),
	Card::GoTo( 27 ),
	Card::GoTo( 29 ),
	Card::GoTo( 21 ),
	Card::GoTo( 12 ),
	Card::GoTo( 8 ),
	Card::GoTo( 22 ),
	Card::GoTo( 15 ),
	Card::GoTo( 24 ),
];

const AMUSEMENT_SPACES: [ Space; 32 ] = [
	other( "gate" , Kind::Gate ),
	stall( "toffee" , 0 , 1 ),
	stall( "kites" , 0 , 1 ),
	other( "surprise" , Kind::Surprise ),
	stall( "hoops" , 1 , 2 ),
	other( "tram_acorn" , Kind::Tram ),
	stall( "ducks" , 1 , 2 ),
	other( "fireflies" , Kind::Show ),
	stall( "teacups" , 2 , 2 ),
	other( "meadow" , Kind::Meadow ),
	stall( "haymaze" , 2 , 2 ),
	other( "surprise" , Kind::Surprise ),
	other( "tram_berry" , Kind::Tram ),
	stall( "helter" , 3 , 3 ),
	stall( "marbles" , 3 , 3 ),
	other( "surprise" , Kind::Surprise ),
	other( "well" , Kind::Well ),
	stall( "owls" , 4 , 3 ),
	stall( "crystal" , 4 , 3 ),
	other( "tram_clover" , Kind::Tram ),
	other( "surprise" , Kind::Surprise ),
	stall( "airship" , 5 , 4 ),
	other( "brass" , Kind::Show ),
	stall( "dragons" , 5 , 4 ),
	other( "surprise" , Kind::Surprise ),
	other( "puddle" , Kind::Puddle ),
	stall( "bouncer" , 6 , 4 ),
	stall( "starswing" , 6 , 4 ),
	other( "tram_daisy" , Kind::Tram ),
	stall( "thunder" , 7 , 5 ),
	other( "surprise" , Kind::Surprise ),
	stall( "lighthouse" , 7 , 5 ),
];

/// Two free stalls for each group, and eight trips.
const AMUSEMENT_CARDS: [ Card; 24 ] = [
	Card::FreeStall( 0 ),
	Card::FreeStall( 0 ),
	Card::FreeStall( 1 ),
	Card::FreeStall( 1 ),
	Card::FreeStall( 2 ),
	Card::FreeStall( 2 ),
	Card::FreeStall( 3 ),
	Card::FreeStall( 3 ),
	Card::FreeStall( 4 ),
	Card::FreeStall( 4 ),
	Card::FreeStall( 5 ),
	Card::FreeStall( 5 ),
	Card::FreeStall( 6 ),
	Card::FreeStall( 6 ),
	Card::FreeStall( 7 ),
	Card::FreeStall( 7 ),
	Card::GoTo( 0 ),
	Card::GoTo( 7 ),
	Card::GoTo( 12 ),
	Card::GoTo( 16 ),
	Card::GoTo( 21 ),
	Card::GoTo( 22 ),
	Card::GoTo( 25 ),
	Card::GoTo( 31 ),
];

impl Park {
	pub fn spaces( self ) -> &'static [ Space ] {
		match self {
			Park::Clover => &CLOVER_SPACES,
			Park::Amusement => &AMUSEMENT_SPACES,
		}
	}

	/// The whole deck, unshuffled.
	pub fn cards( self ) -> &'static [ Card ] {
		match self {
			Park::Clover => &CLOVER_CARDS,
			Park::Amusement => &AMUSEMENT_CARDS,
		}
	}

	/// Where the puddle sends people.
	pub fn meadow( self ) -> usize {
		self.spaces().iter().position( |space| space.kind == Kind::Meadow ).expect( "a meadow" )
	}

	/// The two stalls of a group.
	pub fn pair( self , group: u8 ) -> [ usize; 2 ] {
		let mut found = self.spaces().iter().enumerate().filter_map( |( at , space )| match space.kind {
			Kind::Stall { group: of , .. } if of == group => Some( at ),
			_ => None,
		} );
		[ found.next().expect( "a pair" ) , found.next().expect( "a pair" ) ]
	}

	/// The price of a stall; 0 for any other space.
	pub fn price( self , at: usize ) -> u32 {
		match self.spaces()[ at ].kind {
			Kind::Stall { price , .. } => price,
			_ => 0,
		}
	}
}
