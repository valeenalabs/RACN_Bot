use derive_new::new;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use serde_inline_default::serde_inline_default;

#[derive(new, Serialize, Deserialize)]
#[serde_inline_default]
pub struct Observability {
	/// Unique identifier for the end user
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub user: Option<String>,
	/// Max 256 chars. Groups related requests. Body value overrides x-session-id header.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub session_id: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub trace: Option<Trace>,
	/// Max 16 pairs. Keys ≤ 64 chars. Values ≤ 512 chars.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub metadata: Option<HashMap<String, String>>,
}

#[derive(new, Serialize, Deserialize)]
#[serde_inline_default]
pub struct Trace {
	/// Trace identifier for distributed tracing
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub trace_id: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub trace_name: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub span_name: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub generation_name: Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde_inline_default(None)]
	pub parent_span_id: Option<String>,
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	// ══════════════════════════════════════════════════════════════════════
	// Observability
	// ══════════════════════════════════════════════════════════════════════

	mod observability_tests {
		use super::*;

		#[test]
		fn serialize_minimal() {
			let obs = Observability::new(None, None, None, None);
			let val = serde_json::to_value(&obs).unwrap();
			assert!(val.get("user").is_none());
			assert!(val.get("session_id").is_none());
			assert!(val.get("trace").is_none());
			assert!(val.get("metadata").is_none());
		}

		#[test]
		fn serialize_with_user_only() {
			let obs = Observability::new(
				Some(String::from("user-42")),
				None, None, None,
			);
			let val = serde_json::to_value(&obs).unwrap();
			assert_eq!(val["user"], "user-42");
			assert!(val.get("session_id").is_none());
		}

		#[test]
		fn serialize_full() {
			let mut meta = HashMap::new();
			meta.insert(String::from("env"), String::from("production"));
			meta.insert(String::from("region"), String::from("us-east"));
			let obs = Observability::new(
				Some(String::from("user-42")),
				Some(String::from("sess-abc")),
				Some(Trace::new(
					Some(String::from("trace-123")),
					Some(String::from("llm_request")),
					Some(String::from("openrouter_call")),
					Some(String::from("generation")),
					Some(String::from("span-parent")),
				)),
				Some(meta),
			);
			let val = serde_json::to_value(&obs).unwrap();
			assert_eq!(val["user"], "user-42");
			assert_eq!(val["session_id"], "sess-abc");
			assert_eq!(val["trace"]["trace_id"], "trace-123");
			assert_eq!(val["trace"]["trace_name"], "llm_request");
			assert_eq!(val["trace"]["span_name"], "openrouter_call");
			assert_eq!(val["trace"]["generation_name"], "generation");
			assert_eq!(val["trace"]["parent_span_id"], "span-parent");
			assert_eq!(val["metadata"]["env"], "production");
			assert_eq!(val["metadata"]["region"], "us-east");
		}

		#[test]
		fn serialize_with_empty_metadata_includes_none() {
			// Empty HashMap is still Some(...) so it will be serialized
			let obs = Observability::new(None, None, None, Some(HashMap::new()));
			let val = serde_json::to_value(&obs).unwrap();
			assert_eq!(val["metadata"], json!({}));
		}

		#[test]
		fn deserialize_full() {
			let raw = json!({
				"user": "u1",
				"session_id": "s1",
				"trace": {
					"trace_id": "t1",
					"trace_name": "tn",
					"span_name": "sn",
					"generation_name": "gn",
					"parent_span_id": "ps"
				},
				"metadata": {"key": "val"}
			});
			let obs: Observability = serde_json::from_value(raw).unwrap();
			assert_eq!(obs.user.as_deref(), Some("u1"));
			assert_eq!(obs.session_id.as_deref(), Some("s1"));
			assert_eq!(obs.trace.as_ref().unwrap().trace_id.as_deref(), Some("t1"));
			assert_eq!(obs.trace.as_ref().unwrap().parent_span_id.as_deref(), Some("ps"));
			assert_eq!(obs.metadata.as_ref().unwrap().get("key"), Some(&String::from("val")));
		}

		#[test]
		fn deserialize_minimal() {
			let raw = json!({});
			let obs: Observability = serde_json::from_value(raw).unwrap();
			assert!(obs.user.is_none());
			assert!(obs.session_id.is_none());
			assert!(obs.trace.is_none());
			assert!(obs.metadata.is_none());
		}

		#[test]
		fn roundtrip() {
			let mut meta = HashMap::new();
			meta.insert(String::from("a"), String::from("b"));
			let original = Observability::new(
				Some(String::from("x")),
				Some(String::from("y")),
				Some(Trace::new(Some(String::from("z")), None, None, None, None)),
				Some(meta),
			);
			let json = serde_json::to_string(&original).unwrap();
			let restored: Observability = serde_json::from_str(&json).unwrap();
			assert_eq!(restored.user, original.user);
			assert_eq!(restored.session_id, original.session_id);
			assert_eq!(restored.trace.as_ref().unwrap().trace_id, original.trace.as_ref().unwrap().trace_id);
		}
	}

	// ══════════════════════════════════════════════════════════════════════
	// Trace
	// ══════════════════════════════════════════════════════════════════════

	mod trace_tests {
		use super::*;

		#[test]
		fn serialize_minimal_trace() {
			let trace = Trace::new(None, None, None, None, None);
			let val = serde_json::to_value(&trace).unwrap();
			assert!(val.get("trace_id").is_none());
			assert!(val.get("trace_name").is_none());
			assert!(val.get("span_name").is_none());
			assert!(val.get("generation_name").is_none());
			assert!(val.get("parent_span_id").is_none());
		}

		#[test]
		fn serialize_partial_trace() {
			let trace = Trace::new(
				Some(String::from("tid-1")),
				None,
				Some(String::from("my-span")),
				None,
				None,
			);
			let val = serde_json::to_value(&trace).unwrap();
			assert_eq!(val["trace_id"], "tid-1");
			assert!(val.get("trace_name").is_none());
			assert_eq!(val["span_name"], "my-span");
			assert!(val.get("generation_name").is_none());
			assert!(val.get("parent_span_id").is_none());
		}
	}
}