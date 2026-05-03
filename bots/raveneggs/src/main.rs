use vland_core::BotIdentity;

#[tokio::main]
async fn main() {
	vland_core::run(BotIdentity::Raccooneggs).await.expect("Failed to start Raccooneggs!")
}
