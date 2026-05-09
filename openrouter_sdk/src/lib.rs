use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::fmt::layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub mod client;
mod error;
pub mod message;
pub mod parameter;
pub mod request;
pub mod response;
pub mod tool;

pub(crate) fn init_logging() {
    dotenvy::dotenv().expect(".env file not found!");
    let fmt_layer = layer()
        .with_target(false)
        .with_span_events(FmtSpan::FULL)
        .without_time()
        .compact();

    let filter_layer =
        EnvFilter::try_new(dotenvy::var("RUST_LOG").unwrap_or("info".to_string())).unwrap();

    tracing_subscriber::registry()
        .with(filter_layer)
        .with(fmt_layer)
        .init();
}
