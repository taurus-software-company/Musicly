// src/ui/desktop.rs

use crate::design::tokens::DesignTokens;
use crate::design::components::search_pill::SearchPill;
use crate::design::components::song_card::SongCard;

/// The main Desktop view of the Musicly application.
/// This struct represents the overall layout assembly.
pub struct DesktopView {
    pub tokens: DesignTokens,
    pub search_pill: SearchPill,
    pub song_cards: Vec<SongCard>,
    // Other state/handlers would go here
}

impl DesktopView {
    pub fn new(tokens: DesignTokens) -> Self {
        DesktopView {
            tokens,
            search_pill: SearchPill::default(),
            song_cards: vec![
                SongCard::default(
                    crate::design::components::search_pill::IconTokens { size: 18, stroke: 1.8, cap: "round · Join: round" },
                    "Let It Be".to_string(),
                    "The Beatles".to_string()
                ),
                SongCard::default(
                    crate::design::components::search_pill::IconTokens { size: 18, stroke: 1.8, cap: "round · Join: round" },
                    "Wonderwall".to_string(),
                    "Oasis".to_string()
                ),
            ],
        }
    }

    // This function would be responsible for rendering the Dioxus component tree.
    pub fn render(&self) {
        println!("--- Rendering Desktop View (1440x900) ---");
        println!("Applying Tokens: {:?}", self.tokens);
        println!("Search Pill State: {:?}", self.search_pill.states());
        println!("Rendering {} Song Cards...", self.song_cards.len());
        
        // In a real app, Dioxus rendering logic would be here, applying layout rules.
        for card in &self.song_cards {
            println!("  [SongCard: {} by {} (Active: {})]", card.title, card.artist, card.is_active());
        }
        println!("--------------------------------------");
    }
}