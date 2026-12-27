//! The moves.

use serde_json::json;

use super::board::{ Card , Kind , POCKET_MONEY , PUDDLE_PRICE , Rules , SHOW_PRICE };
use super::dice::Dice;
use super::state::{ Phase , State };

/// A move the rules do not allow. Its text is shown to the player as it is.
#[derive( Debug , Clone , PartialEq , Eq , thiserror::Error )]
#[error( "{0}" )]
pub struct RuleError( pub &'static str );

#[derive( Debug , Clone , Copy , PartialEq , Eq )]
pub enum Action {
	Roll,
	/// Put the free stall on this space.
	Place( usize ),
	/// Buy the stall one stands on, or leave it.
	Buy( bool ),
}

/// Who gets a payment.
#[derive( Clone , Copy )]
enum To {
	Bank,
	Well,
	Seat( usize ),
}

/// Makes one move for `seat`, or refuses it and leaves the state as it was.
pub fn apply(
	state: &mut State,
	dice: &mut dyn Dice,
	seat: usize,
	action: Action,
) -> Result<() , RuleError> {
	if state.phase == Phase::Finished {
		return Err( RuleError( "the game is over" ) );
	}
	if !state.fits() {
		return Err( RuleError( "this park has changed since the game began; restart the game to go on" ) );
	}
	if seat != state.turn {
		return Err( RuleError( "it is not your turn" ) );
	}
	match ( action , state.phase ) {
		( Action::Roll , Phase::Roll ) => {
			let steps = dice.below( 6 ) + 1;
			state.note( Some( seat ) , "rolled" , json!( { "die": steps } ) );
			state.walk( seat , ( state.players[ seat ].at + steps ) % state.park.spaces().len() );
			state.land( seat );
		}
		( Action::Roll , Phase::Buy ) => return Err( RuleError( "say whether you buy the stall first" ) ),
		( Action::Roll , _ ) => return Err( RuleError( "choose where your free stall goes first" ) ),
		( Action::Place( at ) , Phase::Choose ) => {
			if !state.choices.contains( &at ) {
				return Err( RuleError( "your free stall cannot go there" ) );
			}
			state.place_free( seat , at );
			state.next_turn();
		}
		( Action::Place( _ ) , _ ) => return Err( RuleError( "you have no free stall to place" ) ),
		( Action::Buy( yes ) , Phase::Buy ) => {
			let at = state.players[ seat ].at;
			state.phase = Phase::Roll;
			if yes {
				state.buy( seat , at , state.park.price( at ) );
			} else {
				state.note( Some( seat ) , "passed_up" , json!( { "space": at } ) );
			}
			if state.phase == Phase::Roll {
				state.next_turn();
			}
		}
		( Action::Buy( _ ) , _ ) => return Err( RuleError( "there is no stall to buy" ) ),
	}
	state.version += 1;
	Ok( () )
}

impl State {
	/// Walks forwards to a space, collecting pocket money at the gate.
	fn walk( &mut self , seat: usize , to: usize ) {
		let from = self.players[ seat ].at;
		self.players[ seat ].at = to;
		self.note( Some( seat ) , "moved" , json!( { "from": from , "to": to } ) );
		if to < from {
			self.players[ seat ].cash += POCKET_MONEY;
			self.issued += i64::from( POCKET_MONEY );
			self.note( Some( seat ) , "pocket_money" , json!( { "amount": POCKET_MONEY } ) );
		}
	}

	/// Does what the space says, then passes the turn on unless something is
	/// still to do.
	fn land( &mut self , seat: usize ) {
		let at = self.players[ seat ].at;
		match self.park.spaces()[ at ].kind {
			Kind::Gate | Kind::Meadow => {}
			Kind::Well if self.rules == Rules::Standard => {}
			Kind::Tram => {
				self.note( Some( seat ) , "again" , json!( { "space": at } ) );
				return;
			}
			Kind::Stall { price , .. } => self.visit( seat , at , price ),
			Kind::Show => {
				self.pay( seat , self.fees_to() , SHOW_PRICE , "show" , json!( { "space": at } ) );
			}
			Kind::Puddle => {
				if self.pay( seat , self.fees_to() , PUDDLE_PRICE , "puddle" , json!( { "space": at } ) ) {
					let meadow = self.park.meadow();
					self.players[ seat ].at = meadow;
					self.note( Some( seat ) , "moved" , json!( { "from": at , "to": meadow , "carried": true } ) );
				}
			}
			Kind::Well => {
				let amount = std::mem::take( &mut self.well );
				self.players[ seat ].cash += amount;
				self.note( Some( seat ) , "well" , json!( { "amount": amount } ) );
			}
			Kind::Surprise => return self.draw( seat ),
		}
		if self.phase == Phase::Roll {
			self.next_turn();
		}
	}

	/// Who gets what a show or the puddle costs.
	fn fees_to( &self ) -> To {
		match self.rules {
			Rules::Classic => To::Well,
			Rules::Standard => To::Bank,
		}
	}

	fn visit( &mut self , seat: usize , at: usize , price: u32 ) {
		match self.owners[ at ] {
			Some( owner ) if owner == seat => self.note( Some( seat ) , "own_stall" , json!( { "space": at } ) ),
			Some( owner ) => {
				let double = self.owns_pair( owner , at );
				let due = if double { price * 2 } else { price };
				let args = json!( { "space": at , "to": owner , "double": double } );
				self.pay( seat , To::Seat( owner ) , due , "paid_rent" , args );
			}
			None if self.players[ seat ].signs == 0 => {
				self.note( Some( seat ) , "no_signs" , json!( { "space": at } ) );
			}
			None if self.players[ seat ].cash < price && self.rules == Rules::Standard => {
				self.note( Some( seat ) , "too_dear" , json!( { "space": at , "due": price } ) );
			}
			None if self.players[ seat ].cash < price => {
				self.pay( seat , To::Bank , price , "short" , json!( { "space": at } ) );
			}
			None if self.ask_buy && !self.is_computer( seat ) => self.phase = Phase::Buy,
			None => self.buy( seat , at , price ),
		}
	}

	fn buy( &mut self , seat: usize , at: usize , price: u32 ) {
		self.owners[ at ] = Some( seat );
		self.players[ seat ].signs -= 1;
		self.pay( seat , To::Bank , price , "bought" , json!( { "space": at } ) );
	}

	/// Whether `seat` owns both stalls of the pair `at` belongs to.
	pub fn owns_pair( &self , seat: usize , at: usize ) -> bool {
		match self.park.spaces()[ at ].kind {
			Kind::Stall { group , .. } => self.park.pair( group ).iter().all( |at| self.owners[ *at ] == Some( seat ) ),
			_ => false,
		}
	}

	/// Pays what is due, or all that is left. The game ends when that was the
	/// last of it; answers whether it goes on.
	fn pay( &mut self , seat: usize , to: To , due: u32 , kind: &str , mut args: serde_json::Value ) -> bool {
		let amount = due.min( self.players[ seat ].cash );
		self.players[ seat ].cash -= amount;
		match to {
			To::Bank => self.issued -= i64::from( amount ),
			To::Well => self.well += amount,
			To::Seat( owner ) => self.players[ owner ].cash += amount,
		}
		args[ "amount" ] = json!( amount );
		args[ "due" ] = json!( due );
		self.note( Some( seat ) , kind , args );
		if self.players[ seat ].cash > 0 {
			return true;
		}
		self.finish( seat );
		false
	}

	fn finish( &mut self , broke: usize ) {
		self.note( Some( broke ) , "broke" , json!( {} ) );
		self.richest_wins();
	}

	fn richest_wins( &mut self ) {
		self.phase = Phase::Finished;
		let most = self.players.iter().map( |player| player.cash ).max().unwrap_or( 0 );
		self.winners = ( 0..self.players.len() ).filter( |seat| self.players[ *seat ].cash == most ).collect();
		self.note( None , "finished" , json!( { "winners": self.winners , "cash": most } ) );
	}

	/// Draws cards until one can be followed.
	fn draw( &mut self , seat: usize ) {
		loop {
			if self.deck.is_empty() {
				// The used pile is turned over, not shuffled: its first card is next,
				// just as if each card had gone to the bottom of the deck.
				self.deck = std::mem::take( &mut self.used );
				self.deck.reverse();
			}
			let card = self.deck.pop().expect( "the deck never loses a card" );
			self.used.push( card );
			match self.park.cards()[ card ] {
				Card::GoTo( to ) => {
					self.note( Some( seat ) , "card" , json!( { "go_to": to } ) );
					self.walk( seat , to );
					return self.land( seat );
				}
				Card::FreeStall( group ) => {
					self.note( Some( seat ) , "card" , json!( { "free_stall": group } ) );
					if self.players[ seat ].signs == 0 {
						self.note( Some( seat ) , "no_signs" , json!( {} ) );
						return self.next_turn();
					}
					let choices = self.free_places( seat , group );
					match choices.as_slice() {
						// One player has the pair: the card is void.
						[] => self.note( Some( seat ) , "card_void" , json!( { "free_stall": group } ) ),
						[ only ] => {
							self.place_free( seat , *only );
							return self.next_turn();
						}
						_ => {
							self.choices = choices;
							self.phase = Phase::Choose;
							return;
						}
					}
				}
			}
		}
	}

	/// Where a free stall may go: the empty stalls of the pair or, with none,
	/// a rival's when the pair is split between two players.
	fn free_places( &self , seat: usize , group: u8 ) -> Vec<usize> {
		let both = self.park.pair( group );
		let empty: Vec<usize> = both.into_iter().filter( |at| self.owners[ *at ].is_none() ).collect();
		if !empty.is_empty() {
			return empty;
		}
		if self.owners[ both[ 0 ] ] == self.owners[ both[ 1 ] ] {
			return Vec::new();
		}
		both.into_iter().filter( |at| self.owners[ *at ] != Some( seat ) ).collect()
	}

	fn place_free( &mut self , seat: usize , at: usize ) {
		let replaced = self.owners[ at ].replace( seat );
		if let Some( rival ) = replaced {
			self.players[ rival ].signs += 1;
		}
		self.players[ seat ].signs -= 1;
		self.note( Some( seat ) , "free_stall" , json!( { "space": at , "replaced": replaced } ) );
	}

	fn next_turn( &mut self ) {
		self.phase = Phase::Roll;
		self.choices.clear();
		self.turn = ( self.turn + 1 ) % self.players.len();
		if self.turn != self.first {
			return;
		}
		if self.closing > 0 && self.round >= self.closing {
			self.note( None , "closing" , json!( { "rounds": self.round } ) );
			self.richest_wins();
		} else {
			self.round += 1;
		}
	}
}
