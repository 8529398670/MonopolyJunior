//! A person's own settings for the table.

use macros::{ route , schema };
use serde_json::json;

use crate::errors::Result;
use crate::http::Ctx;
use crate::logs::Kind;
use crate::models::play_settings::{ self , Band , Edges , Ground , Middle , Motion , PlaySettings , Shape };

/// A board, theme or shortcut setting changed.
pub( super ) const TOPIC: &str = "settings";

/// How the table looks, moves and sounds for you.
#[schema( name = "PlaySettings" )]
pub struct PlaySettingsRow {
	pub shape: Shape,
	pub edges: Edges,
	pub band: Band,
	/// With the color toward the middle, keep what is on the top row upright instead of upside down.
	pub upright_top: bool,
	pub ground: Ground,
	pub middle: Middle,
	/// Show pictures on the spaces somebody can own as part of a pair.
	pub property_pictures: bool,
	/// Show pictures on all the other spaces.
	pub other_pictures: bool,
	/// Show the names on the spaces where there is room.
	pub names: bool,
	/// Show what each space costs.
	pub prices: bool,
	/// Show a coin beside each price.
	pub coins: bool,
	/// Show each pair's symbol on its color.
	pub symbols: bool,
	/// Give the special spaces, such as the corners, a color of their own.
	pub tints: bool,
	/// Leave the players off the bar across the top; the side panel still lists them.
	pub hide_players: bool,
	pub motion: Motion,
	/// Play sound effects.
	pub sound: bool,
}

impl From<PlaySettings> for PlaySettingsRow {
	fn from( play: PlaySettings ) -> PlaySettingsRow {
		PlaySettingsRow {
			shape: play.shape,
			edges: play.edges,
			band: play.band,
			upright_top: play.upright_top,
			ground: play.ground,
			middle: play.middle,
			property_pictures: play.property_pictures,
			other_pictures: play.other_pictures,
			names: play.names,
			prices: play.prices,
			coins: play.coins,
			symbols: play.symbols,
			tints: play.tints,
			hide_players: play.hide_players,
			motion: play.motion,
			sound: play.sound,
		}
	}
}

#[schema]
pub struct SetPlaySettingsIn {
	#[field( omit )]
	pub shape: Option<Shape>,
	#[field( omit )]
	pub edges: Option<Edges>,
	#[field( omit )]
	pub band: Option<Band>,
	/// With the color toward the middle, keep what is on the top row upright instead of upside down.
	#[field( omit )]
	pub upright_top: Option<bool>,
	#[field( omit )]
	pub ground: Option<Ground>,
	#[field( omit )]
	pub middle: Option<Middle>,
	/// Show pictures on the spaces somebody can own as part of a pair.
	#[field( omit )]
	pub property_pictures: Option<bool>,
	/// Show pictures on all the other spaces.
	#[field( omit )]
	pub other_pictures: Option<bool>,
	/// Show the names on the spaces where there is room.
	#[field( omit )]
	pub names: Option<bool>,
	/// Show what each space costs.
	#[field( omit )]
	pub prices: Option<bool>,
	/// Show a coin beside each price.
	#[field( omit )]
	pub coins: Option<bool>,
	/// Show each pair's symbol on its color.
	#[field( omit )]
	pub symbols: Option<bool>,
	/// Give the special spaces, such as the corners, a color of their own.
	#[field( omit )]
	pub tints: Option<bool>,
	/// Leave the players off the bar across the top; the side panel still lists them.
	#[field( omit )]
	pub hide_players: Option<bool>,
	#[field( omit )]
	pub motion: Option<Motion>,
	/// Play sound effects.
	#[field( omit )]
	pub sound: Option<bool>,
}

#[schema]
pub struct PlaySettingsOut {
	pub ok: bool,
	pub play: PlaySettingsRow,
}

/// Change how the table looks, moves and sounds for you; what is left out stays. Nobody else's table
/// changes, unless an admin mirrors your settings. Your open pages show it at once.
#[route(
	"POST /api/account/play",
	summary = "Change your board settings",
	tag = "Account",
	mcp = "set_play_settings",
	mcp_note = "whoami with full shows the current ones, under play.",
)]
fn set_play_settings( c: &Ctx , input: SetPlaySettingsIn ) -> Result<PlaySettingsOut> {
	let user_id = c.user_id()?;
	let play = c.store()?.write( |tx| {
		play_settings::change( tx , user_id , |play| {
			play.shape = input.shape.unwrap_or( play.shape );
			play.edges = input.edges.unwrap_or( play.edges );
			play.band = input.band.unwrap_or( play.band );
			play.upright_top = input.upright_top.unwrap_or( play.upright_top );
			play.ground = input.ground.unwrap_or( play.ground );
			play.middle = input.middle.unwrap_or( play.middle );
			play.property_pictures = input.property_pictures.unwrap_or( play.property_pictures );
			play.other_pictures = input.other_pictures.unwrap_or( play.other_pictures );
			play.names = input.names.unwrap_or( play.names );
			play.prices = input.prices.unwrap_or( play.prices );
			play.coins = input.coins.unwrap_or( play.coins );
			play.symbols = input.symbols.unwrap_or( play.symbols );
			play.tints = input.tints.unwrap_or( play.tints );
			play.hide_players = input.hide_players.unwrap_or( play.hide_players );
			play.motion = input.motion.unwrap_or( play.motion );
			play.sound = input.sound.unwrap_or( play.sound );
		} )
	} )?;
	c.app.changes.publish( &c.scope()?.id , TOPIC );
	c.audit( Kind::Ui , "changed own board settings" , json!( { "play": play } ) );
	Ok( PlaySettingsOut { ok: true , play: play.into() } )
}
