use vland_core::BotIdentity;

#[tokio::main]
async fn main() {
	vland_core::run(BotIdentity::Raveneggs).await.expect("Failed to start Raveneggs!")
}
