//! The voices and options of live calls: what an account can pick for each
//! provider, and the voices there are. A provider takes them only when a call
//! starts.

use macros::schema;
use serde_json::Value;

use super::Provider;
use crate::errors::{ Result , invalid_field };

const NAME_MAX: usize = 100;

/// How much of something, in the providers' own words.
#[schema( name = "CallLevel" )]
pub enum Level {
	Low,
	Medium,
	High,
}

/// The English a Gemini voice speaks.
#[schema( name = "CallEnglish" )]
pub enum English {
	#[field( rename = "en-US" )]
	American,
	#[field( rename = "en-GB" )]
	British,
	#[field( rename = "en-AU" )]
	Australian,
	#[field( rename = "en-IN" )]
	Indian,
}

/// How an OpenAI call sounds.
#[derive( PartialEq , Eq )]
#[schema( name = "CallOpenAiVoice" )]
pub struct OpenAiVoice {
	/// The id of a voice from GET /api/calls/voices.
	pub voice: String,
	/// How soon it speaks in a pause. low gives the player the most time.
	pub eagerness: Level,
}

/// How a Gemini call sounds.
#[derive( PartialEq , Eq )]
#[schema( name = "CallGeminiVoice" )]
pub struct GeminiVoice {
	/// The id of a voice from GET /api/calls/voices.
	pub voice: String,
	pub language: English,
	/// Whether it is told never to speak while the player does, or left to Gemini's usual way.
	pub waits: bool,
	/// How long it thinks before it speaks. low answers fastest.
	pub thinking: Level,
}

impl Default for OpenAiVoice {
	fn default() -> OpenAiVoice {
		OpenAiVoice { voice: "marin".into() , eagerness: Level::Low }
	}
}

impl Default for GeminiVoice {
	fn default() -> GeminiVoice {
		GeminiVoice { voice: "Fola".into() , language: English::American , waits: true , thinking: Level::Low }
	}
}

impl OpenAiVoice {
	pub fn check( &self ) -> Result<()> {
		if openai().iter().any( |voice| voice.id == self.voice ) {
			return Ok( () );
		}
		Err( invalid_field( "openai" , "OpenAI has no voice with that name" ).into() )
	}
}

impl GeminiVoice {
	/// Google's list is long and changes, so only the look of a name is checked.
	pub fn check( &self ) -> Result<()> {
		if is_name( &self.voice ) {
			return Ok( () );
		}
		Err( invalid_field( "gemini" , "that does not look like the name of a Gemini voice" ).into() )
	}
}

fn is_name( id: &str ) -> bool {
	!id.is_empty() && id.len() <= NAME_MAX && id.bytes().all( |byte| byte.is_ascii_alphanumeric() || b"-_. ".contains( &byte ) )
}

/// One voice of a provider.
#[derive( PartialEq , Eq )]
#[schema( name = "CallVoice" )]
pub struct Voice {
	pub id: String,
	pub name: String,
	/// The language it was made for, such as English, or empty.
	pub language: String,
	/// Its accent, such as British, or empty.
	pub accent: String,
	/// female, male, neutral, or empty when the provider does not say.
	pub gender: String,
	/// What it sounds like, in the provider's words, or empty.
	pub about: String,
	/// Whether the provider puts it before the others.
	pub featured: bool,
}

/// The voices known without asking the provider.
pub fn known( provider: Provider ) -> Vec<Voice> {
	match provider {
		Provider::OpenAi => openai(),
		Provider::Gemini => gemini(),
	}
}

fn openai() -> Vec<Voice> {
	let mut voices = vec![ Voice { featured: true , ..plain( "marin" ) } ];
	voices[ 0 ].name = "Marin".into();
	voices.extend( OPENAI.iter().map( |( id , name , language , accent , gender )| Voice {
		id: id.to_string(),
		name: name.to_string(),
		language: language.to_string(),
		accent: accent.to_string(),
		gender: gender.to_string(),
		about: String::new(),
		featured: false,
	} ) );
	voices
}

fn gemini() -> Vec<Voice> {
	let mut voices = vec![ Voice { featured: true , ..plain( "Fola" ) } ];
	voices.extend( GEMINI.iter().map( |( id , about )| Voice { about: about.to_string() , featured: true , ..plain( id ) } ) );
	voices
}

fn plain( id: &str ) -> Voice {
	Voice {
		id: id.into(),
		name: id.into(),
		language: String::new(),
		accent: String::new(),
		gender: String::new(),
		about: String::new(),
		featured: false,
	}
}

/// The voices in one page of Google's list, without those that cannot be used.
pub fn from_google( page: &Value ) -> Vec<Voice> {
	let read = |voice: &Value| {
		let text = |field: &str| voice[ field ].as_str().unwrap_or_default().trim().chars().take( NAME_MAX ).collect::<String>();
		let id = voice[ "id" ].as_str().filter( |id| is_name( id ) )?;
		let name = Some( text( "display_name" ) ).filter( |name| !name.is_empty() ).unwrap_or_else( || id.to_string() );
		Some( Voice {
			id: id.to_string(),
			name,
			language: "English".into(),
			accent: text( "accent" ),
			gender: text( "gender" ).to_lowercase(),
			about: text( "persona" ),
			featured: false,
		} )
	};
	page[ "voices" ].as_array().into_iter().flatten().filter_map( read ).collect()
}

/// Google's voices after the known ones, which take what Google says about them.
pub fn merged( found: Vec<Voice> ) -> Vec<Voice> {
	let mut all = gemini();
	for voice in found {
		match all.iter_mut().find( |have| have.id == voice.id ) {
			None => all.push( voice ),
			Some( have ) => {
				have.accent = voice.accent;
				have.gender = voice.gender;
				if have.about.is_empty() {
					have.about = voice.about;
				}
			}
		}
	}
	all
}

/// Id, name, language, accent and gender, from OpenAI's guide to live conversations.
const OPENAI: &[ ( &str , &str , &str , &str , &str ) ] = &[
	( "pearl" , "Pearl" , "English" , "Australian" , "female" ),
	( "quartz" , "Quartz" , "English" , "Australian" , "female" ),
	( "ripple" , "Ripple" , "English" , "Australian" , "male" ),
	( "halo" , "Halo" , "English" , "British" , "female" ),
	( "vesper" , "Vesper" , "English" , "British" , "male" ),
	( "aabha" , "Aabha" , "English" , "Indian" , "female" ),
	( "willow" , "Willow" , "English" , "Irish" , "female" ),
	( "stone" , "Stone" , "English" , "Irish" , "male" ),
	( "gleam" , "Gleam" , "English" , "North American" , "female" ),
	( "meridian" , "Meridian" , "English" , "North American" , "male" ),
	( "beacon" , "Beacon" , "English" , "Filipino" , "male" ),
	( "delta" , "Delta" , "English" , "Southern U.S." , "female" ),
	( "cinder" , "Cinder" , "English" , "Southern U.S." , "male" ),
	( "yomna" , "Yomna" , "Arabic" , "Egyptian" , "female" ),
	( "nader" , "Nader" , "Arabic" , "Egyptian" , "male" ),
	( "bossa" , "Bossa" , "Portuguese" , "Brazilian" , "female" ),
	( "tempo" , "Tempo" , "Portuguese" , "Brazilian" , "male" ),
	( "calandria" , "Calandria" , "Spanish" , "Argentine" , "female" ),
	( "compas" , "Compás" , "Spanish" , "Argentine" , "male" ),
	( "hornero" , "Hornero" , "Spanish" , "Argentine" , "male" ),
	( "luciernaga" , "Luciérnaga" , "Spanish" , "Mexican" , "female" ),
	( "destello" , "Destello" , "Spanish" , "Mexican" , "male" ),
	( "senda" , "Senda" , "Spanish" , "Spain" , "female" ),
	( "lino" , "Lino" , "Spanish" , "Spain" , "male" ),
	( "nuri" , "Nuri" , "German" , "" , "female" ),
	( "juni" , "Juni" , "German" , "" , "female" ),
	( "flitz" , "Flitz" , "German" , "" , "male" ),
	( "brise" , "Brise" , "French" , "" , "female" ),
	( "sillage" , "Sillage" , "French" , "" , "male" ),
	( "nira" , "Nira" , "Hindi" , "" , "female" ),
	( "harema" , "Harema" , "Japanese" , "" , "female" ),
	( "shida" , "Shida" , "Japanese" , "" , "male" ),
	( "noeul" , "Noeul" , "Korean" , "" , "female" ),
	( "sandeul" , "Sandeul" , "Korean" , "" , "male" ),
	( "bailin" , "Bailin" , "Mandarin Chinese" , "" , "female" ),
	( "tanyang" , "Tanyang" , "Mandarin Chinese" , "" , "male" ),
	( "yaz" , "Yaz" , "Turkish" , "" , "female" ),
	( "orkun" , "Orkun" , "Turkish" , "" , "male" ),
];

/// Id and character, from the voice options in Google's guide to speech.
const GEMINI: &[ ( &str , &str ) ] = &[
	( "Zephyr" , "Bright" ),
	( "Puck" , "Upbeat" ),
	( "Charon" , "Informative" ),
	( "Kore" , "Firm" ),
	( "Fenrir" , "Excitable" ),
	( "Leda" , "Youthful" ),
	( "Orus" , "Firm" ),
	( "Aoede" , "Breezy" ),
	( "Callirrhoe" , "Easy-going" ),
	( "Autonoe" , "Bright" ),
	( "Enceladus" , "Breathy" ),
	( "Iapetus" , "Clear" ),
	( "Umbriel" , "Easy-going" ),
	( "Algieba" , "Smooth" ),
	( "Despina" , "Smooth" ),
	( "Erinome" , "Clear" ),
	( "Algenib" , "Gravelly" ),
	( "Rasalgethi" , "Informative" ),
	( "Laomedeia" , "Upbeat" ),
	( "Achernar" , "Soft" ),
	( "Alnilam" , "Firm" ),
	( "Schedar" , "Even" ),
	( "Gacrux" , "Mature" ),
	( "Pulcherrima" , "Forward" ),
	( "Achird" , "Friendly" ),
	( "Zubenelgenubi" , "Casual" ),
	( "Vindemiatrix" , "Gentle" ),
	( "Sadachbia" , "Lively" ),
	( "Sadaltager" , "Knowledgeable" ),
	( "Sulafat" , "Warm" ),
];

#[cfg( test )]
mod tests {
	use serde_json::json;

	use super::*;

	#[test]
	fn the_usual_voices_can_be_picked_and_unknown_ones_cannot() {
		OpenAiVoice::default().check().unwrap();
		GeminiVoice::default().check().unwrap();
		assert!( OpenAiVoice { voice: "nobody".into() , ..OpenAiVoice::default() }.check().is_err() );
		for bad in [ "" , "a/b" , "a\"b" , "a\nb" ] {
			assert!( GeminiVoice { voice: bad.into() , ..GeminiVoice::default() }.check().is_err() , "{bad:?}" );
		}
		for provider in [ Provider::OpenAi , Provider::Gemini ] {
			let mut ids: Vec<_> = known( provider ).into_iter().map( |voice| voice.id ).collect();
			let count = ids.len();
			ids.sort();
			ids.dedup();
			assert_eq!( ids.len() , count );
		}
	}

	#[test]
	fn googles_list_adds_to_the_known_voices() {
		let found = from_google( &json!( { "voices": [
			{ "id": "Kore" , "accent": "American" , "gender": "FEMALE" , "persona": "Narrator" },
			{ "id": "Wren" , "display_name": "Wren B" , "accent": "British" , "gender": "female" , "persona": "Warm, Friendly" },
			{ "id": "bad/id" },
			{},
		] } ) );
		assert_eq!( found.len() , 2 );
		let all = merged( found );
		assert_eq!( all.len() , gemini().len() + 1 );
		let kore = all.iter().find( |voice| voice.id == "Kore" ).unwrap();
		assert_eq!( ( kore.about.as_str() , kore.gender.as_str() , kore.featured ) , ( "Firm" , "female" , true ) );
		assert_eq!( all.last().unwrap().name , "Wren B" );
	}
}
