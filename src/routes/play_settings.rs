//! A person's own settings for the table.

use macros::{ route , schema };
use serde_json::json;

use crate::errors::Result;
use crate::http::Ctx;
use crate::logs::Kind;
use crate::models::play_settings::{ self , Look , Motion , PlaySettings };

/// How the table looks, moves and sounds for you.
#[schema( name = "PlaySettings" )]
pub struct PlaySettingsRow {
	pub look: Look,
	/// Whether the middle of the board has its picture or drawings.
	pub center: bool,
	/// Whether the spaces show their names where there is room.
	pub names: bool,
	pub motion: Motion,
	/// Whether the page plays sound effects.
	pub sound: bool,
}

impl From<PlaySettings> for PlaySettingsRow {
	fn from( play: PlaySettings ) -> PlaySettingsRow {
		PlaySettingsRow { look: play.look , center: play.center , names: play.names , motion: play.motion , sound: play.sound }
	}
}

#[schema]
pub struct SetPlaySettingsIn {
	#[field( omit )]
	pub look: Option<Look>,
	/// Show the picture or drawings in the middle of the board.
	#[field( omit )]
	pub center: Option<bool>,
	/// Show the names on the spaces where there is room.
	#[field( omit )]
	pub names: Option<bool>,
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
/// changes. An open page shows it after a reload.
#[route(
	"POST /api/account/play",
	summary = "Change your board settings",
	tag = "Account",
	mcp = "set_play_settings",
	mcp_note = "whoami shows the current ones, under play.",
)]
fn set_play_settings( c: &Ctx , input: SetPlaySettingsIn ) -> Result<PlaySettingsOut> {
	let user_id = c.user_id()?;
	let play = c.store()?.write( |tx| {
		play_settings::change( tx , user_id , |play| {
			play.look = input.look.unwrap_or( play.look );
			play.center = input.center.unwrap_or( play.center );
			play.names = input.names.unwrap_or( play.names );
			play.motion = input.motion.unwrap_or( play.motion );
			play.sound = input.sound.unwrap_or( play.sound );
		} )
	} )?;
	c.audit( Kind::Ui , "changed own board settings" , json!( { "play": play } ) );
	Ok( PlaySettingsOut { ok: true , play: play.into() } )
}
