//! The parks: their spaces in walking order, and their surprise cards. They
//! are read from the files in layouts/ (src/layouts.rs).

use serde::{ Deserialize , Deserializer , Serialize , Serializer };
use serde_json::Value;

use crate::apidoc::{ self , ApiType , Builder };
use crate::layouts;
use macros::schema;

/// The board a table is played on: one of the layouts, stored by its id.
#[derive( Clone , Copy )]
pub struct Park( &'static Layout );

/// A board, as its file describes it.
#[derive( Debug )]
pub struct Layout {
	pub id: String,
	pub name: String,
	/// How many spaces its long side has.
	pub columns: usize,
	/// The address of the picture in the middle, when it has one.
	pub center: Option<String>,
	/// The one for when the board stands on its short side; `center` when none.
	pub center_tall: Option<String>,
	pub scenery: Scenery,
	/// In walking order, from the gate.
	pub spaces: Vec<Space>,
	/// The whole deck, unshuffled.
	pub cards: Vec<Card>,
}

/// What is drawn in the middle of a board with no picture there.
#[schema( name = "GameScenery" )]
pub enum Scenery {
	Fairground,
	Garden,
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

#[derive( Debug , Clone )]
pub struct Space {
	pub name: String,
	/// `art:<name>` for one in static/js/art.js, else an address.
	pub image: String,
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

impl Park {
	/// Where new tables open.
	pub fn standard() -> Park {
		Park( &layouts::known().all()[ 0 ] )
	}

	pub fn all() -> impl Iterator<Item = Park> {
		layouts::known().all().iter().map( Park )
	}

	pub fn parse( id: &str ) -> Option<Park> {
		// What the Amusement Park was called before there were files.
		let id = if id == "amusement" { layouts::AMUSEMENT } else { id };
		layouts::known().get( id ).map( Park )
	}

	pub fn layout( self ) -> &'static Layout {
		self.0
	}

	pub fn spaces( self ) -> &'static [ Space ] {
		&self.0.spaces
	}

	/// The whole deck, unshuffled.
	pub fn cards( self ) -> &'static [ Card ] {
		&self.0.cards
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

/// Games stored before there was a choice are in Clover Park.
impl Default for Park {
	fn default() -> Park {
		Park::parse( "clover" ).unwrap_or_else( Park::standard )
	}
}

impl PartialEq for Park {
	fn eq( &self , other: &Park ) -> bool {
		self.0.id == other.0.id
	}
}

impl std::fmt::Debug for Park {
	fn fmt( &self , f: &mut std::fmt::Formatter<'_> ) -> std::fmt::Result {
		f.write_str( &self.0.name )
	}
}

impl Serialize for Park {
	fn serialize<S: Serializer>( &self , serializer: S ) -> Result<S::Ok , S::Error> {
		serializer.serialize_str( &self.0.id )
	}
}

/// A stored table whose layout is gone is read with the default one, so the
/// list of tables still opens; `State::fits` then stops the game if it has to.
/// A request never gets that far with an unknown id: its schema lists them.
impl<'de> Deserialize<'de> for Park {
	fn deserialize<D: Deserializer<'de>>( deserializer: D ) -> Result<Park , D::Error> {
		let id = String::deserialize( deserializer )?;
		Ok( Park::parse( &id ).unwrap_or_else( Park::standard ) )
	}
}

impl ApiType for Park {
	fn schema( b: &mut Builder ) -> Value {
		b.named( "GamePark" , |_| {
			let ids: Vec<&str> = Park::all().map( |park| park.layout().id.as_str() ).collect();
			apidoc::words( &ids )
		} )
	}
}
