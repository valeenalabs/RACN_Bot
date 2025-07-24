use std::sync::Arc;
use sqlx::PgPool;
use twilight_http::Client;

struct CommandService {
	db_pool: Arc<PgPool>,
	http: Arc<Client>
}