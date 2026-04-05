use derive_new::new;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// Eventually switch this to use thiserror
#[derive(new, Serialize, Deserialize, Debug)]
#[derive(PartialEq)]
pub struct Error {
	#[serde(skip_serializing_if = "Option::is_none")]
	pub code: Option<u16>,
	pub message: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub metadata: Option<Value>,
}

impl From<reqwest::Error> for Error {
	fn from(error: reqwest::Error) -> Self {
		Self::new(
			error.status().map(|i| i.as_u16()),
			error.to_string(),
			None
		)
	}
}

impl From<serde_json::Error> for Error {
	fn from(value: serde_json::Error) -> Self {
		Self::new(
			None,
			value.to_string(),
			None
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	// ── Construction ──────────────────────────────────────────────────────

	#[test]
	fn construct_with_all_fields() {
		let error = Error::new(
			Some(429),
			String::from("rate limited"),
			Some(json!({"retry_after": 30})),
		);
		assert_eq!(error.code, Some(429));
		assert_eq!(error.message, "rate limited");
		assert_eq!(error.metadata, Some(json!({"retry_after": 30})));
	}

	#[test]
	fn construct_minimal() {
		let error = Error::new(None, String::from("something went wrong"), None);
		assert_eq!(error.code, None);
		assert_eq!(error.message, "something went wrong");
		assert_eq!(error.metadata, None);
	}

	// ── Serialization ────────────────────────────────────────────────────

	#[test]
	fn serialize_full_error() {
		let error = Error::new(
			Some(403),
			String::from("forbidden"),
			Some(json!({"reason": "insufficient_quota"})),
		);
		let json = serde_json::to_value(&error).unwrap();
		assert_eq!(json["code"], 403);
		assert_eq!(json["message"], "forbidden");
		assert_eq!(json["metadata"]["reason"], "insufficient_quota");
	}

	#[test]
	fn serialize_minimal_error_skips_nulls() {
		let error = Error::new(None, String::from("oops"), None);
		let json = serde_json::to_value(&error).unwrap();
		assert_eq!(json["message"], "oops");
		assert!(json.get("code").is_none(), "code should be omitted when None");
		assert!(json.get("metadata").is_none(), "metadata should be omitted when None");
	}

	#[test]
	fn serialize_code_only() {
		let error = Error::new(Some(500), String::from("internal"), None);
		let json = serde_json::to_value(&error).unwrap();
		assert_eq!(json["code"], 500);
		assert_eq!(json["message"], "internal");
		assert!(json.get("metadata").is_none());
	}

	// ── Deserialization ──────────────────────────────────────────────────

	#[test]
	fn deserialize_full_error() {
		let raw = json!({
			"code": 422,
			"message": "invalid request body",
			"metadata": {"field": "messages", "issue": "empty"}
		});
		let error: Error = serde_json::from_value(raw).unwrap();
		assert_eq!(error.code, Some(422));
		assert_eq!(error.message, "invalid request body");
		assert_eq!(error.metadata.unwrap()["field"], "messages");
	}

	#[test]
	fn deserialize_minimal_error() {
		let raw = json!({"message": "unknown error"});
		let error: Error = serde_json::from_value(raw).unwrap();
		assert_eq!(error.code, None);
		assert_eq!(error.message, "unknown error");
		assert!(error.metadata.is_none());
	}

	#[test]
	fn deserialize_extra_fields_ignored() {
		let raw = json!({
			"code": 400,
			"message": "bad request",
			"metadata": null,
			"extra_field": "should be ignored"
		});
		let error: Error = serde_json::from_value(raw).unwrap();
		assert_eq!(error.code, Some(400));
		assert_eq!(error.message, "bad request");
		assert!(error.metadata.is_none());
	}

	// ── Round-trip ───────────────────────────────────────────────────────

	#[test]
	fn roundtrip_full() {
		let original = Error::new(
			Some(503),
			String::from("service unavailable"),
			Some(json!({"upstream": "anthropic"})),
		);
		let json = serde_json::to_string(&original).unwrap();
		let restored: Error = serde_json::from_str(&json).unwrap();
		assert_eq!(restored.code, original.code);
		assert_eq!(restored.message, original.message);
		assert_eq!(restored.metadata, original.metadata);
	}

	#[test]
	fn roundtrip_minimal() {
		let original = Error::new(None, String::from("no details"), None);
		let json = serde_json::to_string(&original).unwrap();
		let restored: Error = serde_json::from_str(&json).unwrap();
		assert_eq!(restored.code, None);
		assert_eq!(restored.message, "no details");
		assert!(restored.metadata.is_none());
	}

	// ── From<serde_json::Error> ──────────────────────────────────────────

	#[test]
	fn from_serde_json_error() {
		let result: Result<i32, serde_json::Error> = serde_json::from_str("not a number");
		let serde_err = result.unwrap_err();
		let error = Error::from(serde_err);
		assert!(error.code.is_none());
		assert!(!error.message.is_empty());
		assert!(error.metadata.is_none());
	}

	// ── Equality ─────────────────────────────────────────────────────────

	#[test]
	fn equality_same_fields() {
		let a = Error::new(Some(401), String::from("unauthorized"), None);
		let b = Error::new(Some(401), String::from("unauthorized"), None);
		assert_eq!(a, b);
	}

	#[test]
	fn inequality_different_code() {
		let a = Error::new(Some(401), String::from("err"), None);
		let b = Error::new(Some(403), String::from("err"), None);
		assert_ne!(a, b);
	}

	#[test]
	fn inequality_different_message() {
		let a = Error::new(Some(401), String::from("a"), None);
		let b = Error::new(Some(401), String::from("b"), None);
		assert_ne!(a, b);
	}

	#[test]
	fn inequality_different_metadata() {
		let a = Error::new(Some(401), String::from("err"), Some(json!({"k": 1})));
		let b = Error::new(Some(401), String::from("err"), Some(json!({"k": 2})));
		assert_ne!(a, b);
	}
}