//! Board layouts, read from the .yaml files in `layouts/`. layouts/default.yaml
//! explains the format.
//!
//! The ones in the project are built into the binary. At start, the files in
//! the project's and the app folder's own `layouts/` are read over them, by
//! file name. They are read once; a change needs a restart.

use std::collections::{ BTreeMap , HashMap };
use std::path::Path;
use std::sync::OnceLock;

use bytes::Bytes;
use include_dir::{ Dir , include_dir };

use crate::assets;
use crate::config::yaml::{ self , Kind as Yaml , Node };
use crate::engine::board::{ Card , Kind , Layout , Scenery , Space };

static EMBEDDED: Dir = include_dir!( "$OUT_DIR/layouts" );

/// The layout new tables start with.
pub const DEFAULT: &str = "1990";
/// The Amusement Park, which new tables started with before. Stored tables hold
/// this id, so it stays.
pub const AMUSEMENT: &str = "default";
/// Where the pictures are served.
const URL: &str = "/layouts/";
const PICTURES: [ &str; 6 ] = [ "png" , "jpg" , "jpeg" , "webp" , "gif" , "avif" ];
/// As many pairs as there are colors for.
const MAX_PAIRS: usize = 8;

/// Every layout there is, the default one first.
#[derive( Default )]
pub struct Layouts {
	all: Vec<Layout>,
	/// The pictures they use, by path.
	pictures: HashMap<String , Bytes>,
}

static KNOWN: OnceLock<Layouts> = OnceLock::new();

/// The layouts in use: the built-in ones when none were loaded.
pub fn known() -> &'static Layouts {
	KNOWN.get_or_init( || Layouts::read( &[] ).expect( "the built-in layouts are sound" ) )
}

/// Reads the layouts, once, before anything uses them.
pub fn load( folders: &[ &Path ] ) -> Result<() , String> {
	let read = Layouts::read( folders )?;
	KNOWN.set( read ).map_err( |_| "the layouts were already in use".to_string() )
}

impl Layouts {
	pub fn all( &self ) -> &[ Layout ] {
		&self.all
	}

	pub fn get( &self , id: &str ) -> Option<&Layout> {
		self.all.iter().find( |layout| layout.id == id )
	}

	/// The picture a request path names, if a layout uses it.
	pub fn picture( &self , request_path: &str ) -> Option<( &str , Bytes )> {
		let ( name , bytes ) = self.pictures.get_key_value( request_path.strip_prefix( URL )? )?;
		Some( ( name , bytes.clone() ) )
	}

	fn read( folders: &[ &Path ] ) -> Result<Layouts , String> {
		let mut pictures = HashMap::new();
		let mut found = BTreeMap::new();
		for file in EMBEDDED.files() {
			let Some( id ) = layout_id( file.path() ) else { continue };
			let text = file.contents_utf8().ok_or_else( || format!( "layouts/{id}.yaml is not text" ) )?;
			let from = |name: &str| EMBEDDED.get_file( name ).map( |file| Bytes::from_static( file.contents() ) );
			let layout = parse( &id , text , &from , &mut pictures ).map_err( |err| format!( "layouts/{id}.yaml, {err}" ) )?;
			found.insert( id , layout );
		}
		for folder in folders {
			let Ok( entries ) = std::fs::read_dir( folder ) else { continue };
			for path in entries.filter_map( |entry| Some( entry.ok()?.path() ) ) {
				let Some( id ) = layout_id( &path ) else { continue };
				let text = std::fs::read_to_string( &path ).map_err( |err| format!( "{}: {err}" , path.display() ) )?;
				let from = |name: &str| std::fs::read( folder.join( name ) ).ok().map( Bytes::from );
				let layout = parse( &id , &text , &from , &mut pictures ).map_err( |err| format!( "{}, {err}" , path.display() ) )?;
				found.insert( id , layout );
			}
		}
		let first = found.remove( DEFAULT ).ok_or_else( || format!( "there is no layouts/{DEFAULT}.yaml" ) )?;
		Ok( Layouts { all: std::iter::once( first ).chain( found.into_values() ).collect() , pictures } )
	}
}

/// The id of the layout in a file: its name without `.yaml`.
fn layout_id( path: &Path ) -> Option<String> {
	let id = path.file_name()?.to_str()?.strip_suffix( ".yaml" )?;
	( !id.is_empty() && !id.starts_with( '.' ) ).then( || id.to_string() )
}

type Read<'a> = &'a dyn Fn( &str ) -> Option<Bytes>;

fn fail<T>( node: &Node , message: impl std::fmt::Display ) -> Result<T , String> {
	Err( format!( "line {}: {message}" , node.start.line ) )
}

fn parse( id: &str , text: &str , read: Read , pictures: &mut HashMap<String , Bytes> ) -> Result<Layout , String> {
	let root = yaml::parse( text ).map_err( |err| err.to_string() )?;
	known_keys( &root , &[ "name" , "columns" , "center" , "center_tall" , "scenery" , "spaces" , "trips" ] )?;
	let mut spaces = Vec::new();
	let list = items( &root , "spaces" )?;
	for item in list {
		spaces.push( space( item , read , pictures )? );
	}
	let pairs = check_spaces( &root , list , &spaces )?;

	// Two free stalls for each pair, then the trips. A stored game holds its
	// cards by their place here.
	let mut cards: Vec<Card> = ( 0..pairs ).flat_map( |group| [ Card::FreeStall( group as u8 ); 2 ] ).collect();
	for item in items( &root , "trips" )? {
		let name = scalar( item )?;
		let places: Vec<usize> = ( 0..spaces.len() ).filter( |at| spaces[ *at ].name == name ).collect();
		match places[ .. ] {
			[ at ] if spaces[ at ].kind == Kind::Surprise => return fail( item , "a trip cannot go to a surprise" ),
			[ at ] => cards.push( Card::GoTo( at ) ),
			[] => return fail( item , format!( "no space is called \"{name}\"" ) ),
			_ => return fail( item , format!( "more than one space is called \"{name}\"" ) ),
		}
	}
	if cards.len() == pairs * 2 {
		return fail( &root , "trips needs at least one space" );
	}

	let columns_node = wanted( &root , "columns" )?;
	let columns = number( columns_node )? as usize;
	let rows = ( spaces.len() / 2 + 2 ).saturating_sub( columns );
	if rows < 5 || rows > columns {
		return fail( columns_node , format!( "{columns} columns leave {rows} rows for {} spaces: rows must be 5 or more, and no more than columns" , spaces.len() ) );
	}
	let scenery = match root.get( "scenery" ).map( |entry| &entry.value ) {
		None => Scenery::Garden,
		Some( node ) => match scalar( node )? {
			"garden" => Scenery::Garden,
			"fairground" => Scenery::Fairground,
			_ => return fail( node , "scenery must be fairground or garden" ),
		},
	};
	let mut backdrop = |key: &str| match root.get( key ).map( |entry| &entry.value ) {
		Some( node ) if !node.is_null() => picture( node , scalar( node )? , read , pictures ).map( Some ),
		_ => Ok( None ),
	};
	let ( center , center_tall ) = ( backdrop( "center" )? , backdrop( "center_tall" )? );
	if center.is_none() && center_tall.is_some() {
		return fail( &root , "center_tall needs a center beside it" );
	}
	let name = text_of( &root , "name" )?;
	Ok( Layout { id: id.to_string() , name , columns , center , center_tall , scenery , spaces , cards } )
}

fn space( node: &Node , read: Read , pictures: &mut HashMap<String , Bytes> ) -> Result<Space , String> {
	known_keys( node , &[ "name" , "image" , "type" , "pair" , "price" ] )?;
	let kind_node = wanted( node , "type" )?;
	let kind = match scalar( kind_node )? {
		"gate" => Kind::Gate,
		"stall" => {
			let pair_node = wanted( node , "pair" )?;
			let pair = number( pair_node )?;
			if !( 1..=MAX_PAIRS as u32 ).contains( &pair ) {
				return fail( pair_node , format!( "pair must be 1 to {MAX_PAIRS}" ) );
			}
			let price_node = wanted( node , "price" )?;
			let price = number( price_node )?;
			if !( 1..=9 ).contains( &price ) {
				return fail( price_node , "price must be 1 to 9" );
			}
			Kind::Stall { group: pair as u8 - 1 , price }
		}
		"tram" => Kind::Tram,
		"show" => Kind::Show,
		"meadow" => Kind::Meadow,
		"puddle" => Kind::Puddle,
		"well" => Kind::Well,
		"surprise" => Kind::Surprise,
		other => return fail( kind_node , format!( "\"{other}\" is no type of space; use gate, stall, tram, show, meadow, puddle, well or surprise" ) ),
	};
	if !matches!( kind , Kind::Stall { .. } )
		&& let Some( entry ) = node.get( "pair" ).or( node.get( "price" ) )
	{
		return fail( &entry.value , format!( "only a stall has a {}" , entry.key ) );
	}
	let image_node = wanted( node , "image" )?;
	let image = scalar( image_node )?;
	let image = match image.strip_prefix( "art:" ) {
		Some( _ ) => image.to_string(),
		None => picture( image_node , image , read , pictures )?,
	};
	Ok( Space { name: text_of( node , "name" )? , image , kind } )
}

/// Checks that the spaces make a board, and counts its pairs.
fn check_spaces( root: &Node , list: &[ Node ] , spaces: &[ Space ] ) -> Result<usize , String> {
	if !( 20..=40 ).contains( &spaces.len() ) || !spaces.len().is_multiple_of( 2 ) {
		return fail( root , format!( "a board has an even number of spaces from 20 to 40, not {}" , spaces.len() ) );
	}
	if spaces[ 0 ].kind != Kind::Gate {
		return fail( &list[ 0 ] , "the first space must be the gate" );
	}
	for ( kind , name ) in [ ( Kind::Gate , "gate" ) , ( Kind::Meadow , "meadow" ) , ( Kind::Puddle , "puddle" ) , ( Kind::Well , "well" ) ] {
		let count = spaces.iter().filter( |space| space.kind == kind ).count();
		if count != 1 {
			return fail( root , format!( "there must be one {name}, not {count}" ) );
		}
	}
	let mut prices = vec![ Vec::new(); MAX_PAIRS ];
	for space in spaces {
		if let Kind::Stall { group , price } = space.kind {
			prices[ usize::from( group ) ].push( price );
		}
	}
	let pairs = prices.iter().rposition( |stalls| !stalls.is_empty() ).map_or( 0 , |last| last + 1 );
	if pairs == 0 {
		return fail( root , "there are no stalls" );
	}
	for ( at , stalls ) in prices[ ..pairs ].iter().enumerate() {
		if stalls.len() != 2 {
			return fail( root , format!( "pair {} has {} stalls, not 2" , at + 1 , stalls.len() ) );
		}
		if stalls[ 0 ] != stalls[ 1 ] {
			return fail( root , format!( "the stalls of pair {} have different prices" , at + 1 ) );
		}
	}
	Ok( pairs )
}

/// Reads a picture, and answers with its address. That changes with the file,
/// because browsers keep pictures for days.
fn picture( node: &Node , name: &str , read: Read , pictures: &mut HashMap<String , Bytes> ) -> Result<String , String> {
	let ending = name.rsplit( '.' ).next().unwrap_or_default();
	let is_plain = name.bytes().all( |byte| byte.is_ascii_alphanumeric() || b"/-_.".contains( &byte ) );
	if !is_plain || assets::resolve( name ).as_deref() != Some( name ) || !PICTURES.contains( &ending ) {
		return fail( node , format!( "\"{name}\" is not art:<name>, nor the path of a png, jpg, webp, gif or avif in layouts/ (letters, digits, - and _)" ) );
	}
	let Some( bytes ) = read( name ) else {
		return fail( node , format!( "there is no picture layouts/{name}" ) );
	};
	let tag: String = assets::etag( &bytes ).chars().filter( char::is_ascii_alphanumeric ).collect();
	pictures.insert( name.to_string() , bytes );
	Ok( format!( "{URL}{name}?v={tag}" ) )
}

// ---- Reading the tree ----

fn known_keys( node: &Node , keys: &[ &str ] ) -> Result<() , String> {
	let Some( entries ) = node.entries() else {
		return fail( node , format!( "expected {}, not {}" , keys.join( ", " ) , node.describe() ) );
	};
	match entries.iter().find( |entry| !keys.contains( &entry.key.as_str() ) ) {
		Some( entry ) => Err( format!( "line {}: unknown key \"{}\"" , entry.key_start.line , entry.key ) ),
		None => Ok( () ),
	}
}

fn wanted<'n>( node: &'n Node , key: &str ) -> Result<&'n Node , String> {
	match node.get( key ) {
		Some( entry ) => Ok( &entry.value ),
		None => fail( node , format!( "{key} is missing" ) ),
	}
}

fn items<'n>( node: &'n Node , key: &str ) -> Result<&'n [ Node ] , String> {
	let value = wanted( node , key )?;
	match &value.kind {
		Yaml::Seq { items , .. } => Ok( items ),
		_ => fail( value , format!( "{key} must be a list" ) ),
	}
}

fn scalar( node: &Node ) -> Result<&str , String> {
	match &node.kind {
		Yaml::Scalar { text , .. } => Ok( text ),
		_ => fail( node , format!( "expected a single value, not {}" , node.describe() ) ),
	}
}

fn number( node: &Node ) -> Result<u32 , String> {
	let text = scalar( node )?;
	text.parse().or_else( |_| fail( node , format!( "\"{text}\" is not a whole number" ) ) )
}

fn text_of( node: &Node , key: &str ) -> Result<String , String> {
	let value = wanted( node , key )?;
	let text = scalar( value )?.trim();
	if text.is_empty() || text.chars().count() > 40 {
		return fail( value , format!( "{key} must be 1 to 40 characters" ) );
	}
	Ok( text.to_string() )
}

#[cfg( test )]
mod tests {
	use super::*;

	fn shipped() -> &'static str {
		EMBEDDED.get_file( "default.yaml" ).unwrap().contents_utf8().unwrap()
	}

	fn read( text: &str ) -> Result<Layout , String> {
		let read = |name: &str| ( name == "a/b.png" ).then( || Bytes::from_static( b"picture" ) );
		parse( "test" , text , &read , &mut HashMap::new() )
	}

	#[test]
	fn every_drawn_picture_a_layout_names_exists() {
		let art = include_str!( "../static/js/art.js" );
		for layout in known().all() {
			for space in &layout.spaces {
				let Some( name ) = space.image.strip_prefix( "art:" ) else { continue };
				let is_there = art.contains( &format!( "\t\t{name}: '<" ) ) || art.contains( &format!( " {name}: \"#" ) );
				assert!( is_there , "{}: {} has no picture {name}" , layout.id , space.name );
			}
		}
	}

	#[test]
	fn a_picture_can_be_a_file_and_so_can_the_center() {
		let text = shipped().replace( "\"art:gate\"" , "a/b.png" ).replace( "columns: 10" , "columns: 11\ncenter: a/b.png" );
		let layout = read( &text ).unwrap();
		assert!( layout.spaces[ 0 ].image.starts_with( "/layouts/a/b.png?v=" ) );
		assert_eq!( ( layout.columns , layout.center.as_ref() ) , ( 11 , Some( &layout.spaces[ 0 ].image ) ) );
	}

	#[test]
	fn a_mistake_is_refused_and_says_what_is_wrong() {
		for ( from , to , message ) in [
			( "\"art:gate\"" , "a/none.png" , "there is no picture layouts/a/none.png" ),
			( "\"art:gate\"" , "../secret.png" , "is not art:<name>" ),
			( "type: gate" , "type: go" , "\"go\" is no type of space" ),
			( "type: gate" , "type: tram" , "the first space must be the gate" ),
			( "type: gate" , "type: gate\n    price: 2" , "only a stall has a price" ),
			( "type: well" , "type: tram" , "there must be one well, not 0" ),
			( "columns: 10" , "columns: 10\ncenter_tall: a/b.png" , "center_tall needs a center" ),
			( "columns: 10" , "columns: 16" , "16 columns leave 2 rows" ),
			( "columns: 10" , "colums: 10" , "unknown key \"colums\"" ),
			( "  - \"Front Gate\"" , "  - \"Nowhere\"" , "no space is called \"Nowhere\"" ),
			( "pair: 1\n    price: 1" , "pair: 2\n    price: 2" , "pair 1 has 0 stalls" ),
		] {
			assert!( shipped().contains( from ) , "{from}" );
			let refused = read( &shipped().replace( from , to ) ).unwrap_err();
			assert!( refused.contains( message ) , "{refused}" );
			assert!( refused.starts_with( "line " ) , "{refused}" );
		}
	}

	#[test]
	fn a_folder_adds_layouts_and_replaces_built_in_ones() {
		let folder = tempfile::tempdir().unwrap();
		let text = shipped().replace( "\"Amusement Park\"" , "\"Mine\"" );
		std::fs::write( folder.path().join( "clover.yaml" ) , &text ).unwrap();
		std::fs::write( folder.path().join( "mine.yaml" ) , &text ).unwrap();
		let layouts = Layouts::read( &[ folder.path() ] ).unwrap();
		assert_eq!( layouts.all()[ 0 ].id , DEFAULT );
		for id in [ "clover" , "mine" ] {
			assert_eq!( layouts.get( id ).unwrap().name , "Mine" );
		}
	}
}
