// src/ai/provider.rs

use crate::domain::song::Song;
use crate::error::MusiclyError;

/// The core trait defining the contract for all Music AI providers.
pub trait MusicAi: Send + Sync {
    /// Analyzes a song to generate insights.
    fn analyze(&self, song: &Song) -> Result<AiInsight, MusiclyError>;

    /// Generates a practice plan based on the song.
    fn practice_plan(&self, song: &Song) -> Result<Vec<String>, MusiclyError>;

    /// Suggests ways to simplify the song.
    fn suggest_simplification(&self, song: &Song) -> Result<Vec<String>, MusiclyError>;
}

// Define the insight structure (Placeholder)
#[derive(Debug)]
pub struct AiInsight {
    pub analysis_summary: String,
    pub difficulty_rating: String,
}
