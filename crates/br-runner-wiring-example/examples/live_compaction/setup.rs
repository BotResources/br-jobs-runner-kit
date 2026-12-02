//! The provider client from the environment. No value of a credential is printed.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use br_llm_clients_anthropic::{AnthropicClient, AnthropicConfig};
use br_llm_clients_aws_bedrock::{
    AwsCredentials, BedrockClient, BedrockConfig, BedrockCredential, StaticCredentials,
};
use br_llm_clients_common_call::ObservedClient;
use br_llm_clients_common_http::{Endpoint, HttpClient, HttpConfig, Secret};
use br_llm_clients_core::{CacheRequirement, ClientSettings, MaxOutputTokens, ReasoningLevel};
use br_llm_clients_gcp_vertex::{ServiceAccountKey, VertexClient, VertexConfig, VertexCredential};
use br_llm_messages::ModelName;
use br_runner_wiring_example::compaction::Failure;
use serde_json::json;

const ALWAYS_THINKING: [&str; 3] = ["claude-fable-5-1", "claude-opus-5-5", "claude-sonnet-5-5"];

pub struct Choice {
    pub provider: String,
    pub model: String,
    /// `5m` or `1h`, given to the client through the cache options of its settings.
    pub ttl: String,
    /// False hides the native compaction of the model: the harness asks for a text summary.
    pub native: bool,
    pub threshold: u64,
}

impl Choice {
    pub fn from_env() -> Result<Self, Failure> {
        Ok(Self {
            provider: required("LIVE_PROVIDER")?,
            model: required("LIVE_MODEL")?,
            ttl: optional("LIVE_TTL").unwrap_or_else(|| "5m".to_owned()),
            native: optional("LIVE_SUMMARY").as_deref() != Some("text"),
            threshold: optional("LIVE_THRESHOLD")
                .map(|t| t.parse())
                .transpose()?
                .unwrap_or(7000),
        })
    }

    pub fn thinking(&self) -> bool {
        // A Bedrock inference profile id ends with the model id.
        ALWAYS_THINKING
            .iter()
            .any(|model| self.model.as_str().ends_with(model))
    }

    fn settings(&self, provider_name: &str) -> Result<ClientSettings, Failure> {
        let reasoning = if self.thinking() {
            ReasoningLevel::Low
        } else {
            ReasoningLevel::Off
        };
        let options = BTreeMap::from([(
            provider_name.to_owned(),
            json!({ "messages": { "ttl": self.ttl } }),
        )]);
        Ok(ClientSettings::new(
            ModelName::new(self.model.clone())?,
            reasoning,
            CacheRequirement::Required,
            MaxOutputTokens::new(4096)?,
        )
        .with_cache_options(options))
    }
}

/// The provider client the choice names.
pub fn client(choice: &Choice) -> Result<Box<dyn ObservedClient>, Failure> {
    {
        let http = HttpClient::new(
            HttpConfig::new(
                Duration::from_secs(10),
                Duration::from_secs(120),
                Duration::from_secs(120),
            )
            .with_total_timeout(Duration::from_secs(300)),
        )
        .map_err(|_| "the HTTP client cannot be built")?;
        match choice.provider.as_str() {
            "anthropic" => {
                let key = Secret::new(required("ANTHROPIC_API_KEY")?)
                    .map_err(|_| "ANTHROPIC_API_KEY is not a valid key")?;
                let mut config = AnthropicConfig::new(key);
                if let Some(base) = optional("ANTHROPIC_BASE_URL") {
                    config = config.with_base(
                        Endpoint::https(&base).map_err(|_| "ANTHROPIC_BASE_URL is not valid")?,
                    );
                }
                let settings = choice.settings(br_llm_clients_anthropic::PROVIDER_NAME)?;
                Ok(Box::new(
                    AnthropicClient::new(settings, config, http).map_err(|e| e.to_string())?,
                ))
            }
            "vertex" => {
                let path = required("VERTEX_AI_CREDENTIALS_FILE")?;
                let key = ServiceAccountKey::from_json(&std::fs::read_to_string(path)?)
                    .map_err(|_| "VERTEX_AI_CREDENTIALS_FILE is not a usable key")?;
                let config = VertexConfig::new(
                    required("VERTEX_AI_PROJECT_ID")?,
                    required("VERTEX_AI_LOCATION")?,
                    VertexCredential::ServiceAccount(key),
                );
                let settings = choice.settings(br_llm_clients_gcp_vertex::PROVIDER_NAME)?;
                Ok(Box::new(
                    VertexClient::new(settings, config, http).map_err(|e| e.to_string())?,
                ))
            }
            "bedrock" => {
                let secret = Secret::new(required("AWS_SECRET_ACCESS_KEY")?)
                    .map_err(|_| "AWS_SECRET_ACCESS_KEY is empty")?;
                let mut credentials =
                    AwsCredentials::new(required("AWS_ACCESS_KEY_ID")?, secret)
                        .map_err(|_| "AWS_ACCESS_KEY_ID is not a valid access key id")?;
                if let Some(token) = optional("AWS_SESSION_TOKEN") {
                    credentials = credentials.with_session_token(
                        Secret::new(token).map_err(|_| "AWS_SESSION_TOKEN is empty")?,
                    );
                }
                let config = BedrockConfig::new(
                    required("AWS_REGION")?,
                    BedrockCredential::Sigv4(Arc::new(StaticCredentials::new(credentials))),
                );
                let settings = choice.settings(br_llm_clients_aws_bedrock::PROVIDER_NAME)?;
                Ok(Box::new(
                    BedrockClient::new(settings, config, http).map_err(|e| e.to_string())?,
                ))
            }
            other => {
                Err(format!("LIVE_PROVIDER {other} is not anthropic, vertex or bedrock").into())
            }
        }
    }
}

fn required(name: &str) -> Result<String, Failure> {
    optional(name).ok_or_else(|| format!("{name} is not set or is empty").into())
}

fn optional(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}
