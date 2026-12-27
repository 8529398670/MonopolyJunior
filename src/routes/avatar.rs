use axum::http::header;
use macros::{ route , schema };

use crate::errors::{ Result , not_found };
use crate::http::{ Ctx , Response };
use crate::models::User;
use crate::models::avatar;
use crate::models::direct::Person;

/// The change topic of people's names and avatars.
const TOPIC: &str = "people";

/// Tells the open pages that someone's name or avatar changed.
pub( super ) fn people_changed( c: &Ctx ) -> Result<()> {
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	Ok( () )
}

#[schema]
pub struct AvatarOut {
	pub ok: bool,
	/// You, with the avatar as it is now.
	pub person: Person,
}

fn done( c: &Ctx , user: User ) -> Result<AvatarOut> {
	people_changed( c )?;
	Ok( AvatarOut { ok: true , person: user.into() } )
}

#[schema]
pub struct SetAvatarIn {
	#[field( one_of = [ "icon" , "emoji" ] , error = "kind must be icon or emoji" )]
	pub kind: String,
	/// For an icon: one the account screen offers, a Bootstrap icon's name without bi-, such as
	/// star-fill.
	#[field( omit , nullable )]
	pub icon: Option<String>,
	/// For an emoji: a single emoji.
	#[field( omit , nullable )]
	pub emoji: Option<String>,
	/// The background: 0 to 11.
	#[field( minimum = 0 , maximum = 11 , default = 0 , error = "color must be 0 to 11" )]
	pub color: u64,
}

/// An icon or an emoji on one of 12 colors. It replaces a picture.
#[route( "POST /api/account/avatar" , summary = "Set your avatar" , tag = "Account" , mcp = "set_avatar" )]
fn set_avatar( c: &Ctx , input: SetAvatarIn ) -> Result<AvatarOut> {
	let user_id = c.user_id()?;
	let user = c.store()?.write( |tx| avatar::set( tx , user_id , &input.kind , input.icon , input.emoji , input.color ) )?;
	done( c , user )
}

/// Back to your initials.
#[route( "POST /api/account/avatar/clear" , summary = "Remove your avatar" , tag = "Account" , mcp = "clear_avatar" , destructive )]
fn clear_avatar( c: &Ctx ) -> Result<AvatarOut> {
	let user_id = c.user_id()?;
	let user = c.store()?.write( |tx| avatar::clear( tx , user_id ) )?;
	done( c , user )
}

/// The body is a PNG of at most 2048 by 2048 pixels, within server.body_limit_bytes. It is cropped to
/// a square and kept at 128 by 128; nothing else from the file is kept. A browser session sends its
/// csrf token in the X-CSRF-Token header.
#[route(
	"POST /api/account/avatar/image",
	summary = "Upload an avatar picture",
	tag = "Account",
	body_type = "application/octet-stream",
	mcp_http = "Picture bytes: MCP messages are JSON. Send the file to this address with the same key.",
)]
fn upload_avatar( c: &Ctx ) -> Result<AvatarOut> {
	let user_id = c.user_id()?;
	let png = avatar::prepare( &c.body_bytes()? )?;
	let user = c.store()?.write( |tx| avatar::set_picture( tx , user_id , &png ) )?;
	done( c , user )
}

#[schema]
pub struct GetAvatarImageIn {
	#[field( path , minimum = 1 , error = "invalid user id" )]
	pub user_id: u64,
	/// The picture's version, from the avatar's image: a new picture has a new address.
	#[field( query )]
	pub v: Option<u64>,
}

#[route(
	"GET /api/people/{user_id}/avatar.png",
	summary = "Someone's avatar picture",
	tag = "Messages",
	errors = [ 404 ],
	reply_type = "image/png",
	reply_description = "128 by 128 pixels",
	mcp_http = "Picture bytes: MCP messages are JSON. GET this address with the same key.",
)]
fn get_avatar_image( c: &Ctx , input: GetAvatarImageIn ) -> Result<Response> {
	let png = c.store()?.read( |tx| avatar::picture( tx , input.user_id ) )?.ok_or_else( || not_found( "no picture" ) )?;
	let keep = if input.v.is_some() { "private, max-age=604800" } else { "private, no-store" };
	Ok( Response::bytes( 200 , "image/png" , png )
		.header( header::CACHE_CONTROL , keep )
		.header( header::VARY , "Cookie, Authorization" ) )
}
