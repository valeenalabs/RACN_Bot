use vland_core::BotIdentity;

#[tokio::main]
async fn main() {
	vland_core::run(BotIdentity::Gooseeggs).await.expect("Failed to start Gooseeggs!")
}
