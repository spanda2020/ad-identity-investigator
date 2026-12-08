use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use crate::{
    Result,
    config::{OLLAMA_URL, Provider},
};

pub const MODEL: &str = "text-embedding-3-small";
pub const DIMENSIONS: usize = 256;

pub struct Embedder {
    client: reqwest::Client,
    model: String,
    api_key: Option<String>,
}

#[derive(Deserialize)]
struct OpenAiResponse {
    data: Vec<OpenAiEmbedding>,
}

#[derive(Deserialize)]
struct OpenAiEmbedding {
    embedding: Vec<f32>,
}

#[derive(Deserialize)]
struct OllamaResponse {
    embeddings: Vec<Vec<f32>>,
}

impl Embedder {
    pub fn new() -> Result<Self> {
        let (default_model, api_key) = match Provider::from_env("RAG_EMBED_PROVIDER")? {
            Provider::OpenAi => {
                let key = std::env::var("OPENAI_API_KEY")
                    .ok()
                    .filter(|key| !key.trim().is_empty())
                    .ok_or("Set OPENAI_API_KEY or use RAG_PROVIDER=ollama")?;
                (MODEL, Some(key))
            }
            Provider::Ollama => ("embeddinggemma", None),
        };
        let model = std::env::var("RAG_EMBED_MODEL").unwrap_or_else(|_| default_model.to_owned());
        if model.trim().is_empty() {
            return Err("RAG_EMBED_MODEL cannot be empty".into());
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(120))
            .build()?;
        Ok(Self {
            client,
            model,
            api_key,
        })
    }

    pub fn index_path(&self) -> &'static str {
        if self.api_key.is_some() {
            "target/rag.duckdb"
        } else {
            "target/rag-ollama.duckdb"
        }
    }

    pub fn index_model(&self) -> String {
        if self.api_key.is_some() {
            self.model.clone()
        } else {
            format!("ollama:{}", self.model)
        }
    }

    pub async fn embed(&self, input: &str) -> Result<Vec<f32>> {
        let vectors = if let Some(api_key) = &self.api_key {
            let response: OpenAiResponse = self.client
                .post("https://api.openai.com/v1/embeddings")
                .bearer_auth(api_key)
                .json(&json!({"model": self.model, "input": input, "dimensions": DIMENSIONS, "encoding_format": "float"}))
                .send().await?.error_for_status()?.json().await?;
            response
                .data
                .into_iter()
                .map(|item| item.embedding)
                .collect()
        } else {
            let response: OllamaResponse = self.client
                .post(format!("{OLLAMA_URL}/api/embed"))
                .json(&json!({"model": self.model, "input": input, "dimensions": DIMENSIONS, "truncate": false}))
                .send().await.map_err(|error| format!("Could not call Ollama at {OLLAMA_URL}: {error}"))?
                .error_for_status()?.json().await?;
            response.embeddings
        };
        let [vector]: [Vec<f32>; 1] = vectors
            .try_into()
            .map_err(|_| "Expected one embedding per request")?;
        if vector.len() != DIMENSIONS
            || vector.iter().any(|n| !n.is_finite())
            || vector.iter().all(|n| *n == 0.0)
        {
            return Err(format!("Model {} returned an invalid embedding. This index requires {DIMENSIONS} finite dimensions and a nonzero vector.", self.model).into());
        }
        Ok(vector)
    }
}
