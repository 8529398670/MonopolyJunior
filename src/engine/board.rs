//! The park as data: its spaces in walking order, and the surprise cards.
//!
//! The words for each `id` are in config/language.yaml, and its picture in
//! static/js/art.js.

/// What happens on a space.
#[derive( Debug , Clone , Copy , PartialEq , Eq )]
pub enum Kind {
	/// Where everyone starts; passing it pays pocket money.
	Gate,
	/// A stall to own. The two stalls of a group are a pair.
	Stall { group: u8 , price: u32 },
	/// Roll again.
	Tram,
	/// Costs `SHOW_PRICE`, which goes into the well.
	Show,
	/// Nothing happens.
	Meadow,
	/// Costs `PUDDLE_PRICE`, into the well, and sends you to the meadow.
	Puddle,
	/// Whoever lands here takes what is in it.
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
#[cfg( test )]
pub const GROUPS: u8 = 7;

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

pub const SPACES: [ Space; 30 ] = [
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

pub const MEADOW: usize = 9;

/// The deck: two free stalls for each group, and ten trips.
pub const CARDS: [ Card; 24 ] = [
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

/// The two stalls of a group.
pub fn pair( group: u8 ) -> [ usize; 2 ] {
	let mut found = SPACES.iter().enumerate().filter_map( |( at , space )| match space.kind {
		Kind::Stall { group: of , .. } if of == group => Some( at ),
		_ => None,
	} );
	[ found.next().expect( "a pair" ) , found.next().expect( "a pair" ) ]
}

/// The price of a stall; 0 for any other space.
pub fn price( at: usize ) -> u32 {
	match SPACES[ at ].kind {
		Kind::Stall { price , .. } => price,
		_ => 0,
	}
}
