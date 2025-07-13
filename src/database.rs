use std::sync::LazyLock;
use rusqlite::{Connection, Result};
pub fn start() -> Result<()> {

	let conn = Connection::open_in_memory()?;

	println!("Database connection established!");
	Ok(())

}