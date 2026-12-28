//! Every stored record and the rules on it. A rule that has to hold on every
//! door (the web, MCP, the command line) lives here, never in a route
//! (STRUCT-3).
//!
//! A function takes the transaction it works in (`tx: &Tx`) and answers a
//! [`Refusal`](crate::errors::Refusal) when it says no. One that must do slow
//! work first (bcrypt, files) takes the `&Store` and opens its own. None of
//! them writes the activity log: the route or job that called does.

pub mod api_keys;
pub mod attempts;
pub mod avatar;
pub mod credentials;
pub mod direct;
pub mod games;
pub mod login_tokens;
pub mod messages;
pub mod mirrors;
pub mod owner;
pub mod page;
pub mod roles;
pub mod sessions;
pub mod soft_delete;
pub mod transfer;
pub mod user_data;
pub mod users;
pub mod view_links;

pub mod agent;
pub mod appearance;
pub mod calls;
pub mod files;
pub mod ip_names;
pub mod invite_links;
pub mod passwords;
pub mod play_settings;
pub mod shortcuts;
pub mod two_factor;
pub mod voice;
pub mod webhooks;

pub use api_keys::ApiKey;
pub use owner::By;
pub use roles::Role;
pub use sessions::Session;
pub use users::{ Kind , User };
