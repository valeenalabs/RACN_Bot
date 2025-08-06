use sqlx::PgPool;
use std::sync::Arc;
use twilight_http::Client;

struct CommandService {
    db_pool: Arc<PgPool>,
    http: Arc<Client>,
}
z