use derive_new::new;
use serde::{Deserialize, Serialize};
use crate::openrouter_sdk::messages::AssistantMessage;

#[allow(clippy::too_many_arguments)]
#[derive(new, Serialize, Deserialize)]
pub struct Response {
	/// Unique completion identifier
	pub id: String,
	/// "chat.completion"
	pub object: String,
	/// Unix timestamp
	pub created: i64,
	/// Model actually used
	pub model: String,
	#[serde(skip_serializing_if = "Option::is_none")]
	pub system_fingerprint: Option<String>,
	/// Tier used by upstream provider
	#[serde(skip_serializing_if = "Option::is_none")]
	pub service_tier: Option<String>,
	pub choices: Vec<ChatChoice>,
	pub usage: ChatUsage,
}

#[derive(Serialize, Deserialize)]
pub struct ChatChoice {
	/// "stop" "length" "tool_calls" "content_filter" "error"
	pub finish_reason: String,
	pub message: AssistantMessage,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct ChatUsage {
	pub prompt_tokens: u32,
	pub completion_tokens: u32,
	pub total_tokens: u32,
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::openrouter_sdk::messages::{Content, Role};
	use serde_json::json;

	fn sample_response_json() -> serde_json::Value {
		json!({
			"id": "gen-abc123",
			"object": "chat.completion",
			"created": 1700000000,
			"model": "anthropic/claude-3.5-sonnet",
			"system_fingerprint": "fp_abc",
			"service_tier": "default",
			"choices": [
				{
					"finish_reason": "stop",
					"message": {
						"role": "assistant",
						"content": "The answer is 42."
					}
				}
			],
			"usage": {
				"prompt_tokens": 10,
				"completion_tokens": 5,
				"total_tokens": 15
			}
		})
	}

	// ══════════════════════════════════════════════════════════════════════
	// ChatUsage
	// ══════════════════════════════════════════════════════════════════════

	mod chat_usage_tests {
		use super::*;

		#[test]
		fn deserialize_usage() {
			let raw = json!({
				"prompt_tokens": 100,
				"completion_tokens": 50,
				"total_tokens": 150
			});
			let usage: ChatUsage = serde_json::from_value(raw).unwrap();
			assert_eq!(usage.prompt_tokens, 100);
			assert_eq!(usage.completion_tokens, 50);
			assert_eq!(usage.total_tokens, 150);
		}

		#[test]
		fn serialize_usage() {
			let usage = ChatUsage {
				prompt_tokens: 20,
				completion_tokens: 10,
				total_tokens: 30,
			};
			let val = serde_json::to_value(&usage).unwrap();
			assert_eq!(val["prompt_tokens"], 20);
			assert_eq!(val["completion_tokens"], 10);
			assert_eq!(val["total_tokens"], 30);
		}

		#[test]
		fn usage_roundtrip() {
			let original = ChatUsage {
				prompt_tokens: 500,
				completion_tokens: 200,
				total_tokens: 700,
			};
			let json = serde_json::to_string(&original).unwrap();
			let restored: ChatUsage = serde_json::from_str(&json).unwrap();
			assert_eq!(restored, original);
		}

		#[test]
		fn usage_equality() {
			let a = ChatUsage { prompt_tokens: 1, completion_tokens: 2, total_tokens: 3 };
			let b = ChatUsage { prompt_tokens: 1, completion_tokens: 2, total_tokens: 3 };
			assert_eq!(a, b);
		}

		#[test]
		fn usage_inequality() {
			let a = ChatUsage { prompt_tokens: 1, completion_tokens: 2, total_tokens: 3 };
			let b = ChatUsage { prompt_tokens: 1, completion_tokens: 2, total_tokens: 4 };
			assert_ne!(a, b);
		}
	}

	// ══════════════════════════════════════════════════════════════════════
	// ChatChoice
	// ══════════════════════════════════════════════════════════════════════

	mod chat_choice_tests {
		use super::*;

		#[test]
		fn deserialize_choice_stop() {
			let raw = json!({
				"finish_reason": "stop",
				"message": {
					"role": "assistant",
					"content": "Hello!"
				}
			});
			let choice: ChatChoice = serde_json::from_value(raw).unwrap();
			assert_eq!(choice.finish_reason, "stop");
			assert_eq!(choice.message.role, Role::Assistant);
			assert_eq!(choice.message.content, Some(Content::Text(String::from("Hello!"))));
		}

		#[test]
		fn deserialize_choice_length() {
			let raw = json!({
				"finish_reason": "length",
				"message": {
					"role": "assistant",
					"content": "Truncated response..."
				}
			});
			let choice: ChatChoice = serde_json::from_value(raw).unwrap();
			assert_eq!(choice.finish_reason, "length");
		}

		#[test]
		fn deserialize_choice_with_refusal() {
			let raw = json!({
				"finish_reason": "content_filter",
				"message": {
					"role": "assistant",
					"content": null,
					"refusal": "I cannot fulfill this request."
				}
			});
			let choice: ChatChoice = serde_json::from_value(raw).unwrap();
			assert_eq!(choice.finish_reason, "content_filter");
			assert!(choice.message.content.is_none());
			assert_eq!(choice.message.refusal, Some(String::from("I cannot fulfill this request.")));
		}

		#[test]
		fn deserialize_choice_with_reasoning() {
			let raw = json!({
				"finish_reason": "stop",
				"message": {
					"role": "assistant",
					"content": "4",
					"reasoning": "2+2=4"
				}
			});
			let choice: ChatChoice = serde_json::from_value(raw).unwrap();
			assert_eq!(choice.message.reasoning, Some(String::from("2+2=4")));
		}

		#[test]
		fn deserialize_choice_with_parts_content() {
			let raw = json!({
				"finish_reason": "stop",
				"message": {
					"role": "assistant",
					"content": [{"type": "text", "text": "multi-part response"}]
				}
			});
			let choice: ChatChoice = serde_json::from_value(raw).unwrap();
			assert_eq!(choice.finish_reason, "stop");
			assert!(choice.message.content.is_some());
		}

		#[test]
		fn deserialize_choice_error() {
			let raw = json!({
				"finish_reason": "error",
				"message": {
					"role": "assistant",
					"content": null
				}
			});
			let choice: ChatChoice = serde_json::from_value(raw).unwrap();
			assert_eq!(choice.finish_reason, "error");
		}
	}

	// ══════════════════════════════════════════════════════════════════════
	// Response
	// ══════════════════════════════════════════════════════════════════════

	mod response_tests {
		use super::*;

		#[test]
		fn deserialize_full_response() {
			let response: Response = serde_json::from_value(sample_response_json()).unwrap();
			assert_eq!(response.id, "gen-abc123");
			assert_eq!(response.object, "chat.completion");
			assert_eq!(response.created, 1700000000);
			assert_eq!(response.model, "anthropic/claude-3.5-sonnet");
			assert_eq!(response.system_fingerprint, Some(String::from("fp_abc")));
			assert_eq!(response.service_tier, Some(String::from("default")));
			assert_eq!(response.choices.len(), 1);
			assert_eq!(response.choices[0].finish_reason, "stop");
			assert_eq!(response.usage.prompt_tokens, 10);
			assert_eq!(response.usage.completion_tokens, 5);
			assert_eq!(response.usage.total_tokens, 15);
		}

		#[test]
		fn deserialize_response_without_optional_fields() {
			let raw = json!({
				"id": "gen-min",
				"object": "chat.completion",
				"created": 0,
				"model": "openai/gpt-4",
				"choices": [],
				"usage": {"prompt_tokens": 0, "completion_tokens": 0, "total_tokens": 0}
			});
			let response: Response = serde_json::from_value(raw).unwrap();
			assert!(response.system_fingerprint.is_none());
			assert!(response.service_tier.is_none());
			assert!(response.choices.is_empty());
		}

		#[test]
		fn deserialize_response_multiple_choices() {
			let raw = json!({
				"id": "gen-multi",
				"object": "chat.completion",
				"created": 1234,
				"model": "meta-llama/llama-3-70b",
				"choices": [
					{"finish_reason": "stop", "message": {"role": "assistant", "content": "A"}},
					{"finish_reason": "stop", "message": {"role": "assistant", "content": "B"}},
					{"finish_reason": "stop", "message": {"role": "assistant", "content": "C"}}
				],
				"usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8}
			});
			let response: Response = serde_json::from_value(raw).unwrap();
			assert_eq!(response.choices.len(), 3);
			assert_eq!(response.choices[0].finish_reason, "stop");
		}

		#[test]
		fn serialize_response() {
			let response = Response::new(
				String::from("gen-xyz"),
				String::from("chat.completion"),
				1700000000,
				String::from("google/gemini-pro"),
				Some(String::from("fp-gemini")),
				Some(String::from("premium")),
				vec![ChatChoice {
					finish_reason: String::from("stop"),
					message: AssistantMessage::new(
						Role::Assistant,
						Some(Content::Text(String::from("Hi"))),
						None, None, None,
					),
				}],
				ChatUsage { prompt_tokens: 8, completion_tokens: 3, total_tokens: 11 },
			);
			let val = serde_json::to_value(&response).unwrap();
			assert_eq!(val["id"], "gen-xyz");
			assert_eq!(val["model"], "google/gemini-pro");
			assert_eq!(val["choices"][0]["message"]["content"], "Hi");
		}

		#[test]
		fn response_roundtrip() {
			let original = Response::new(
				String::from("rt-1"),
				String::from("chat.completion"),
				999,
				String::from("m"),
				None,
				None,
				vec![ChatChoice {
					finish_reason: String::from("stop"),
					message: AssistantMessage::new(
						Role::Assistant,
						Some(Content::Text(String::from("reply"))),
						None, None, None,
					),
				}],
				ChatUsage { prompt_tokens: 1, completion_tokens: 1, total_tokens: 2 },
			);
			let json = serde_json::to_string(&original).unwrap();
			let restored: Response = serde_json::from_str(&json).unwrap();
			assert_eq!(restored.id, original.id);
			assert_eq!(restored.model, original.model);
			assert_eq!(restored.choices.len(), original.choices.len());
			assert_eq!(restored.usage, original.usage);
		}
	}
}
