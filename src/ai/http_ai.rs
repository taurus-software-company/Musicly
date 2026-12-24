// src/ai/http_ai.rs

use crate::domain::song::Song;
use crate::ai::provider::{MusicAi, AiInsight};
use crate::error::MusiclyError;
use crate::config::Config;

/// An AI provider that communicates with an external HTTP service (e.g., OpenAI compatible API).
pub struct HttpAi {
    config: Config,
    // Actual HTTP client setup would be injected here
}

impl HttpAi {
    pub fn new(config: Config) -> Self {
        HttpAi { config }
    }
}

impl MusicAi for HttpAi {
    fn analyze(&self, song: &Song) -> Result<AiInsight, MusiclyError> {
        println!("HttpAi: Sending song analysis request to API endpoint: {}", self.config.api_key.as_deref().unwrap_or("NO_KEY"));
        
        // --- REAL IMPLEMENTATION: HTTP Request to LLM API goes here ---

        if self.config.api_key.is_none() {
            return Err(MusiclyError::AiError("API Key not configured for HttpAi.".to_string()));
        }

        // Mock successful response
        Ok(AiInsight {
            analysis_summary: format!("API analysis for '{}' complete. Key: {}", song.title, song.key),
            difficulty_rating: "Expert".to_string(),
        })
    }

    fn practice_plan(&self, song: &Song) -> Result<Vec<String>, MusiclyError> {
        println!("HttpAi: Generating practice plan via API for '{}'...", song.title);
        // --- REAL IMPLEMENTATION: HTTP Request for practice plan ---
        Ok(vec![format!("API-generated practice for {}.", song.title)])
    }

    fn suggest_simplification(&self, song: &Song) -> Result<Vec<String>, MusiclyError> {
        println!("HttpAi: Suggesting simplification via API for '{}'...", song.title);
        // --- REAL IMPLEMENTATION: HTTP Request for simplification ---
        Ok(vec!["Review complex harmonies.".to_string()])
    }
}