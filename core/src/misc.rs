use anyhow::anyhow;
use tracing::error;

pub async fn request_cat_fact(client: reqwest::Client) -> String {
    const API_URL: &str = "https://meowfacts.herokuapp.com/";

    let response = client
        .get(API_URL)
        .send()
        .await
        .inspect_err(|e| error!("There was en error with the cat fact API: {e}"))
        .unwrap();

    let body_text = response
        .text()
        .await
        .unwrap_or_else(|_| anyhow!("failed to read body text for cat fact!").to_string());
    serde_json::from_str(&body_text).unwrap_or(String::from("meow"))
}
