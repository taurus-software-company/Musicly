// src/ai/mock_ai.rs

use crate::domain::song::Song;
use crate::ai::provider::MusicAi;
use crate::error::MusiclyError;

/// A deterministic, offline AI provider used for testing and defaults.
pub struct MockAi;

impl MusicAi for MockAi {
    fn analyze(&self, song: &Song) -> Result<crate::ai::provider::AiInsight, MusiclyError> {
        println!("MockAi: Analyzing song '{}'...", song.title);
        Ok(crate::ai::provider::AiInsight {
            analysis_summary: format!("Deterministic analysis for '{}'. Key: {}", song.title, song.key),
            difficulty_rating: "Beginner".to_string(),
        })
    }

    fn practice_plan(&self, song: &Song) -> Result<Vec<String>, MusiclyError> {
        println!("MockAi: Generating practice plan for '{}'...", song.title);
        Ok(vec![
            format!("Practice the chord changes in the {} key.", song.key),
            "Focus on smooth transitions.".to_string(),
        ])
    }

    fn suggest_simplification(&self, song: &Song) -> Result<Vec<String>, MusiclyError> {
        println!("MockAi: Suggesting simplification for '{}'...", song.title);
        Ok(vec![
            "Try reducing the chord voicing complexity.".to_string(),
            "Simplify rhythmic patterns.".to_string(),
        ])
    }
}