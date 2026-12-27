//! The game as a seat, or someone watching, sees it. Nothing but the deck's
//! order and the seed is secret, and neither is here.

use macros::schema;

use super::board::{ Park , Rules };
use super::state::{ LogEntry , Phase , State };

#[schema]
pub struct PlayerView {
	pub user_id: u64,
	pub name: String,
	pub character: String,
	pub bot: bool,
	/// Whether the computer is playing this person's seat for them.
	pub auto: bool,
	/// How well a bot plays: easy, normal or hard. Empty for a person.
	pub level: String,
	/// The space they stand on, by its place in the park.
	pub at: usize,
	/// That space's name. Only MCP tools send it.
	#[field( omit )]
	pub space: Option<String>,
	pub cash: u32,
	/// Signs they have left to put up.
	pub signs: u32,
}

/// What you may do now.
#[schema]
pub struct Legal {
	pub roll: bool,
	/// The spaces your free stall may go on; send one with the place action.
	pub place: Vec<usize>,
	/// Whether you may buy the stall you stand on, or pass.
	pub buy: bool,
}

/// A stall somebody has.
#[schema]
pub struct StallView {
	pub space: usize,
	pub name: String,
	/// The seat that has it, or null for nobody.
	pub owner: Option<usize>,
	pub owner_name: Option<String>,
}

/// The game as one seat sees it.
#[schema( name = "GameView" )]
pub struct View {
	/// Your seat, or null when you are watching.
	pub you: Option<usize>,
	/// The park it is played in; get_board has its spaces.
	pub park: Park,
	/// The rules it is played by: standard (2006) or classic (1990).
	pub rules: Rules,
	pub players: Vec<PlayerView>,
	/// The seat that owns each space of the park, or null.
	pub owners: Vec<Option<usize>>,
	/// The stalls somebody has, by name. Only MCP tools send it.
	#[field( omit )]
	pub stalls: Option<Vec<StallView>>,
	/// Money in the wishing well, for whoever lands on it. Always 0 in the standard rules.
	pub well: u32,
	pub phase: Phase,
	pub turn: usize,
	/// How many rounds have begun.
	pub round: u32,
	/// The park closes after this many rounds and the richest player wins; 0 never closes.
	pub closing: u32,
	/// Where the free stall being placed may go.
	pub choices: Vec<usize>,
	/// The seats that won, once the game is finished: more than one when they tie.
	pub winners: Vec<usize>,
	pub version: u64,
	pub log: Vec<LogEntry>,
	pub legal: Legal,
}

pub fn view_for( state: &State , you: Option<usize> ) -> View {
	let on_turn = you == Some( state.turn );
	View {
		you,
		park: state.park,
		rules: state.rules,
		players: state
			.players
			.iter()
			.map( |player| PlayerView {
				user_id: player.user_id,
				name: player.name.clone(),
				character: player.character.clone(),
				bot: player.bot,
				auto: player.auto,
				level: player.level.clone(),
				at: player.at,
				space: None,
				cash: player.cash,
				signs: player.signs,
			} )
			.collect(),
		owners: state.owners.clone(),
		stalls: None,
		well: state.well,
		phase: state.phase,
		turn: state.turn,
		round: state.round,
		closing: state.closing,
		choices: state.choices.clone(),
		winners: state.winners.clone(),
		version: state.version,
		log: state.log.clone(),
		legal: Legal {
			roll: on_turn && state.phase == Phase::Roll,
			place: if on_turn { state.choices.clone() } else { Vec::new() },
			buy: on_turn && state.phase == Phase::Buy,
		},
	}
}
