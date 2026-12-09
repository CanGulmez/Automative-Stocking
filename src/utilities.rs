/**
 * Some useful utilities of the application
 */

use std::*;

pub fn _get_date() -> String
{
	let date = String::new();

	let system = time::UNIX_EPOCH;

	let now = time::SystemTime::now();

	let ret: time::Duration = now.duration_since(system).unwrap();

	println!("{}", ret.as_secs() / (365 * 24 * 60 * 60));

	date
}