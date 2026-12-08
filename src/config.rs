use crate::Result;

pub const OLLAMA_URL: &str = "http://127.0.0.1:11434";

pub enum Provider {
    OpenAi,
    Ollama,
}

impl Provider {
    pub fn from_env(setting: &str) -> Result<Self> {
        let value = std::env::var(setting)
            .or_else(|_| std::env::var("RAG_PROVIDER"))
            .unwrap_or_else(|_| "openai".to_owned());
        match value.as_str() {
            "openai" => Ok(Self::OpenAi),
            "ollama" => Ok(Self::Ollama),
            _ => Err(format!("{setting} or RAG_PROVIDER must be openai or ollama").into()),
        }
    }
}
