use std::time::Duration;
use derive_new::new;
use opentelemetry::{global};
use opentelemetry::global::BoxedTracer;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use anyhow::Result;

#[derive(new)]
pub struct Telemetry {
	pub user_id: u64,
	pub user: String,
	pub message: String,
	pub response: String,
}

