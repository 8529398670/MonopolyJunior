//! Where chance comes from.

/// A source of fair random numbers.
pub trait Dice {
	fn next_u64( &mut self ) -> u64;

	/// A number from 0 up to, not including, `limit`, each equally likely.
	fn below( &mut self , limit: usize ) -> usize {
		let limit = limit as u64;
		// The numbers past the last whole multiple would favour the low ones.
		let fair = u64::MAX - u64::MAX % limit;
		loop {
			let number = self.next_u64();
			if number < fair {
				return ( number % limit ) as usize;
			}
		}
	}
}

pub fn shuffle<T>( dice: &mut dyn Dice , items: &mut [ T ] ) {
	for last in ( 1..items.len() ).rev() {
		items.swap( last , dice.below( last + 1 ) );
	}
}

/// The operating system's generator: what real games use, so no roll can be
/// worked out from earlier ones.
pub struct SystemDice;

impl Dice for SystemDice {
	fn next_u64( &mut self ) -> u64 {
		let mut bytes = [ 0; 8 ];
		getrandom::fill( &mut bytes ).expect( "the system has no random numbers" );
		u64::from_le_bytes( bytes )
	}
}

/// A repeatable source (splitmix64), for tests and the arena.
pub struct SeededDice( pub u64 );

impl Dice for SeededDice {
	fn next_u64( &mut self ) -> u64 {
		self.0 = self.0.wrapping_add( 0x9e37_79b9_7f4a_7c15 );
		let mut mixed = self.0;
		mixed = ( mixed ^ ( mixed >> 30 ) ).wrapping_mul( 0xbf58_476d_1ce4_e5b9 );
		mixed = ( mixed ^ ( mixed >> 27 ) ).wrapping_mul( 0x94d0_49bb_1331_11eb );
		mixed ^ ( mixed >> 31 )
	}
}
