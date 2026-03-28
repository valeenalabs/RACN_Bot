use vland_core::BotIdentity;

#[tokio::main]
async fn main() {
	vland_core::run(BotIdentity::Gooseegs).await.expect("Failed to start Gooseeggs!")
}
