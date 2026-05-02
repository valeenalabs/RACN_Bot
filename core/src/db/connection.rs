use std::str::FromStr;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};

pub async fn db_connection(database_url: String) -> anyhow::Result<Pool<Sqlite>> {
	let options = SqliteConnectOptions::from_str(&database_url)
		?.optimize_on_close(true, 100);

	Ok(SqlitePoolOptions::new()
		.max_connections(5)
		.connect_with(options)
		.await?)
}