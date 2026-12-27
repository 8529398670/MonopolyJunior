//! A person's avatar: an icon or an emoji on one of the page's colors, or a
//! picture.
//!
//! A picture is never kept as it was sent. It is decoded, cropped to a square,
//! scaled down and written out as a fresh PNG, so nothing else in the file
//! survives. It has a bucket of its own, not the account record that every
//! request reads.

use macros::schema;
use serde::{ Deserialize , Serialize };

use super::{ User , users };
use crate::brand;
use crate::db::{ AVATARS , Tx , USERS };
use crate::encryption;
use crate::errors::{ Result , invalid , invalid_field , not_found };
use crate::time::Time;

/// How many colors the page has (avatar.js, game.css).
pub const COLORS: u64 = 12;
/// The side of a stored picture, in pixels.
const SIDE: usize = 128;
/// The longest side a picture may arrive with.
const SIDE_MAX: usize = 2048;

/// The Bootstrap icons an avatar may be, without "bi-", in the order the page
/// offers them (avatar.js).
pub const ICONS: &[ &str ] = &[
	"person-fill" , "emoji-smile-fill" , "star-fill" , "heart-fill" , "lightning-fill" , "fire",
	"tree-fill" , "flower1" , "flower2" , "sun-fill" , "moon-stars-fill" , "cloud-fill",
	"droplet-fill" , "snow" , "gem" , "trophy-fill" , "shield-fill" , "rocket-takeoff-fill",
	"compass-fill" , "hexagon-fill" , "house-fill" , "bank2" , "balloon-fill" , "bug-fill",
	"cup-hot-fill" , "feather" , "egg-fried" , "music-note-beamed" , "palette-fill" , "puzzle-fill",
	"robot" , "flag-fill" , "key-fill" , "hammer" , "tools" , "bicycle",
	"airplane-fill" , "car-front-fill" , "globe-americas" , "award-fill" , "dice-5-fill" , "controller",
	"suit-spade-fill" , "suit-heart-fill" , "suit-club-fill" , "suit-diamond-fill",
];

#[schema( name = "Avatar" )]
pub struct Avatar {
	#[field( one_of = [ "icon" , "emoji" , "image" ] )]
	pub kind: String,
	/// For an icon: a Bootstrap icon's name without bi-.
	#[field( omit )]
	pub icon: Option<String>,
	/// For an emoji: the one emoji.
	#[field( omit )]
	pub emoji: Option<String>,
	/// The background: a number into the page's 12 colors, from 0.
	pub color: u64,
	/// For a picture: its version, for the v of its address. It changes with every picture.
	#[field( omit )]
	pub image: Option<u64>,
}

#[derive( Debug , Serialize , Deserialize )]
struct Picture {
	png: String,
}

fn is_joiner( c: char ) -> bool {
	matches!( c , '\u{200d}' | '\u{fe0e}' | '\u{fe0f}' | '\u{20e3}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}' )
}

fn is_picture( c: char ) -> bool {
	matches!( c , '\u{203c}' | '\u{2049}' | '\u{2190}'..='\u{2bff}' | '\u{3030}' | '\u{303d}' | '\u{3297}' | '\u{3299}' | '\u{1f000}'..='\u{1faff}' )
}

/// Whether `text` is one emoji: one picture with its modifiers, several joined
/// into one, or the two letters of a flag.
fn is_one_emoji( text: &str ) -> bool {
	if text.len() > 64 || !text.chars().all( |c| is_joiner( c ) || is_picture( c ) ) {
		return false;
	}
	let ( mut pictures , mut flag_letters , mut before ) = ( 0 , 0 , ' ' );
	for c in text.chars() {
		if matches!( c , '\u{1f1e6}'..='\u{1f1ff}' ) {
			flag_letters += 1;
		} else if !is_joiner( c ) && before != '\u{200d}' {
			pictures += 1;
		}
		before = c;
	}
	!text.starts_with( is_joiner ) && matches!( ( pictures , flag_letters ) , ( 1 , 0 ) | ( 0 , 2 ) )
}

fn save( tx: &Tx , user_id: u64 , avatar: Option<Avatar> ) -> Result<User> {
	let user = tx.update::<User>( USERS , user_id , |user| {
		user.avatar = avatar;
		Ok( () )
	} )?;
	user.ok_or_else( || not_found( "no such user" ).into() )
}

/// Sets an icon or an emoji. A picture is given up.
pub fn set( tx: &Tx , user_id: u64 , kind: &str , icon: Option<String> , emoji: Option<String> , color: u64 ) -> Result<User> {
	if color >= COLORS {
		return Err( invalid_field( "color" , format!( "color must be 0 to {}" , COLORS - 1 ) ).into() );
	}
	let mut avatar = Avatar { kind: kind.to_string() , icon: None , emoji: None , color , image: None };
	match kind {
		"icon" => {
			let icon = icon.filter( |icon| ICONS.contains( &icon.as_str() ) );
			avatar.icon = Some( icon.ok_or_else( || invalid_field( "icon" , "icon must be one the account screen offers" ) )? );
		}
		"emoji" => {
			let emoji = emoji.map( |emoji| emoji.trim().to_string() ).filter( |emoji| is_one_emoji( emoji ) );
			avatar.emoji = Some( emoji.ok_or_else( || invalid_field( "emoji" , "emoji must be a single emoji" ) )? );
		}
		_ => return Err( invalid_field( "kind" , "kind must be icon or emoji" ).into() ),
	}
	forget( tx , user_id )?;
	save( tx , user_id , Some( avatar ) )
}

/// Back to initials.
pub fn clear( tx: &Tx , user_id: u64 ) -> Result<User> {
	forget( tx , user_id )?;
	save( tx , user_id , None )
}

/// The picture as it is stored, made from a PNG. Slow, so it is done before
/// the write.
pub fn prepare( sent: &[ u8 ] ) -> Result<Vec<u8>> {
	brand::square_png( sent , SIDE , SIDE_MAX )
		.ok_or_else( || invalid( format!( "the picture must be a PNG of at most {SIDE_MAX} by {SIDE_MAX} pixels" ) ).into() )
}

/// Makes a prepared picture the avatar.
pub fn set_picture( tx: &Tx , user_id: u64 , png: &[ u8 ] ) -> Result<User> {
	let color = users::require( tx , user_id )?.avatar.map_or( 0 , |avatar| avatar.color );
	tx.put( AVATARS , user_id , &Picture { png: encryption::base64( png ) } )?;
	// The time, so a picture set after another was removed has a new address too.
	let version = Time::now().unix_millis().unsigned_abs();
	save( tx , user_id , Some( Avatar { kind: "image".into() , icon: None , emoji: None , color , image: Some( version ) } ) )
}

/// An account's picture, when its avatar is one.
pub fn picture( tx: &Tx , user_id: u64 ) -> Result<Option<Vec<u8>>> {
	Ok( tx.get::<Picture>( AVATARS , user_id )?.and_then( |picture| encryption::from_base64( &picture.png ) ) )
}

/// Drops an account's stored picture.
pub fn forget( tx: &Tx , user_id: u64 ) -> Result<()> {
	tx.delete( AVATARS , user_id )?;
	Ok( () )
}

#[cfg( test )]
mod tests {
	use super::*;
	use crate::models::credentials::test_support::{ account , store };
	use crate::models::{ By , Role };

	/// A PNG of one color.
	fn sample( width: u32 , height: u32 ) -> Vec<u8> {
		let mut out = Vec::new();
		let mut encoder = png::Encoder::new( &mut out , width , height );
		encoder.set_color( png::ColorType::Rgb );
		let pixels = [ 200 , 40 , 90 ].repeat( ( width * height ) as usize );
		encoder.write_header().unwrap().write_image_data( &pixels ).unwrap();
		out
	}

	#[test]
	fn an_emoji_is_one_emoji() {
		for good in [ "🐸" , "⛰️" , "👩‍🚀" , "👍🏽" , "🇳🇴" , "🏴󠁧󠁢󠁥󠁮󠁧󠁿" , "⭐" ] {
			assert!( is_one_emoji( good ) , "{good}" );
		}
		for bad in [ "" , "a" , "hi" , "🐸🐸" , "🇳" , "🐸 " , "\u{202e}🐸" , "\u{200d}" , "<b>" ] {
			assert!( !is_one_emoji( bad ) , "{bad:?}" );
		}
	}

	#[test]
	fn icons_and_colors_are_checked() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		let icon = |name: &str , color| store.write( |tx| set( tx , ann , "icon" , Some( name.into() ) , None , color ) );
		assert_eq!( icon( "star-fill" , 3 ).unwrap().avatar.unwrap().icon.unwrap() , "star-fill" );
		assert!( icon( "nope" , 3 ).is_err() );
		assert!( icon( "star-fill" , COLORS ).is_err() );
		assert!( store.write( |tx| set( tx , ann , "image" , None , None , 0 ) ).is_err() );
		assert!( store.write( |tx| clear( tx , ann ) ).unwrap().avatar.is_none() );
	}

	#[test]
	fn a_picture_is_made_small_and_square() {
		let ( _folder , store ) = store();
		let ann = account( &store , "Ann" , Role::User ).id;
		assert!( prepare( b"not a picture" ).is_err() );
		assert!( prepare( &sample( SIDE_MAX as u32 + 1 , 1 ) ).is_err() );
		let png = prepare( &sample( 300 , 200 ) ).unwrap();
		let header = png::Decoder::new( std::io::Cursor::new( &png ) ).read_info().unwrap().info().size();
		assert_eq!( header , ( SIDE as u32 , SIDE as u32 ) );
		let user = store.write( |tx| set_picture( tx , ann , &png ) ).unwrap();
		assert!( user.avatar.unwrap().image.is_some() );
		assert_eq!( store.read( |tx| picture( tx , ann ) ).unwrap() , Some( png ) );
		store.write( |tx| users::delete( tx , &By::Operator , ann ) ).unwrap();
		assert_eq!( store.read( |tx| picture( tx , ann ) ).unwrap() , None );
	}
}
