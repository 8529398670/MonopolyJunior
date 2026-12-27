//! Gathers what of layouts/ goes into the binary: the layouts, and the
//! pictures they name. Anything else in the folder stays out.

use std::path::{ Path , PathBuf };
use std::{ env , fs };

fn main() {
	println!( "cargo:rerun-if-changed=layouts" );
	println!( "cargo:rerun-if-changed=build.rs" );
	let source = PathBuf::from( env::var( "CARGO_MANIFEST_DIR" ).unwrap() ).join( "layouts" );
	let target = PathBuf::from( env::var( "OUT_DIR" ).unwrap() ).join( "layouts" );
	let _ = fs::remove_dir_all( &target );
	fs::create_dir_all( &target ).unwrap();
	let mut files = Vec::new();
	list( &source , &mut files );
	let is_layout = |path: &Path| path.parent() == Some( &*source ) && path.extension().is_some_and( |end| end == "yaml" );
	let named: String = files
		.iter()
		.filter( |path| is_layout( path ) )
		.map( |path| fs::read_to_string( path ).unwrap() )
		.flat_map( |text| text.lines().map( |line| format!( "{line}\n" ) ).collect::<Vec<_>>() )
		.filter( |line| !line.trim_start().starts_with( '#' ) )
		.collect();
	for path in &files {
		let name = path.strip_prefix( &source ).unwrap();
		if is_layout( path ) || named.contains( &name.to_string_lossy().replace( '\\' , "/" ) ) {
			let copy = target.join( name );
			fs::create_dir_all( copy.parent().unwrap() ).unwrap();
			fs::copy( path , copy ).unwrap();
		}
	}
}

fn list( folder: &Path , files: &mut Vec<PathBuf> ) {
	let Ok( entries ) = fs::read_dir( folder ) else { return };
	for path in entries.map( |entry| entry.unwrap().path() ) {
		if path.is_dir() {
			list( &path , files );
		} else {
			files.push( path );
		}
	}
}
