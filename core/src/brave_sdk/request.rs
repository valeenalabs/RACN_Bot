use std::sync::OnceLock;
use derive_new::new;
use serde::Serialize;
use anyhow::Result;

const API_UR: &str = "https://api.search.brave.com/res/v1/web/search";
static BRAVE_API_KEY: OnceLock<String> = OnceLock::new();

#[derive(new, Debug, Serialize)]
pub struct Request {

}

impl Request {
	pub async fn send(&self, client: reqwest::Client) -> Result<()> {
		Ok(())
	}
}