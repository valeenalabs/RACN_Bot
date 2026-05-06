use derive_new::new;

#[derive(new)]
pub struct Telemetry {
    pub user_id: u64,
    pub user: String,
    pub message: String,
    pub response: String,
}
