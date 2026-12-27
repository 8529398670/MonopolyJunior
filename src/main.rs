mod apidoc;
mod app;
mod app_info;
mod assets;
mod backup;
mod banner;
mod brand;
mod config;
#[cfg( test )]
mod contract_tests;
mod control;
mod db;
mod disk;
mod encryption;
mod engine;
mod error_page;
mod errors;
mod features;
mod healthcheck;
mod http;
mod instance_logs;
mod instances;
mod jobs;
mod language;
mod layouts;
mod live;
mod logs;
mod maintenance;
mod manage;
mod mcp;
mod metrics;
mod models;
mod pages;
mod rotate;
mod routes;
mod security;
mod server;
mod speakers;
mod tables;
mod time;

use std::process::ExitCode;

const USAGE: &str = "usage: server [command]

With no command, runs the web server.

  config ...   reads, checks and changes config.yaml
  arena [n]    plays n games between computer players and reports on them
  health       asks the running server whether it is up
  manage ...   works on accounts, keys, backups and logs (see: manage help)
  version      says which build this is
  help         prints this";

fn main() -> ExitCode {
	let arguments: Vec<String> = std::env::args().skip( 1 ).collect();
	let ( command , rest ) = match arguments.split_first() {
		Some( ( command , rest ) ) => ( command.as_str() , rest ),
		None => ( "" , &[][ .. ] ),
	};
	let ( label , result ) = match command {
		"" => ( "[fatal]" , server::run() ),
		"config" => ( "error:" , config::command::run( rest ) ),
		"arena" => ( "error:" , arena( rest ) ),
		"health" => ( "unhealthy:" , healthcheck::run() ),
		"manage" => ( "error:" , manage::run( rest ) ),
		"version" | "--version" | "-version" => {
			println!( "{}" , app_info::version_line() );
			return ExitCode::SUCCESS;
		}
		"help" | "-h" | "--help" => {
			println!( "{USAGE}" );
			return ExitCode::SUCCESS;
		}
		unknown => {
			eprintln!( "{USAGE}" );
			( "error:" , Err( anyhow::anyhow!( "unknown command \"{unknown}\"" ) ) )
		}
	};
	match result {
		Ok( () ) => ExitCode::SUCCESS,
		Err( err ) => {
			eprintln!( "{label} {err:#}" );
			ExitCode::FAILURE
		}
	}
}

fn arena( arguments: &[ String ] ) -> errors::Result<()> {
	let games = match arguments.first() {
		Some( text ) => text.parse().ok().filter( |games| *games > 0 ),
		None => Some( 1000 ),
	};
	let games = games.ok_or_else( || anyhow::anyhow!( "usage: server arena [games]" ) )?;
	engine::arena::run( games ).map_err( anyhow::Error::msg )
}
