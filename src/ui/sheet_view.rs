// src/ui/sheet_view.rs

use crate::domain::song::Song;
use crate::design::tokens::DesignTokens;
use crate::design::components::song_card::SongCard;

/// Renders the sheet music view for a given song.
pub struct SheetView {
    pub tokens: DesignTokens,
    pub song: Song,
}

impl SheetView {
    pub fn new(tokens: DesignTokens, song: Song) -> Self {
        SheetView { tokens, song }
    }

    pub fn render(&self) {
        println!("--- Rendering Sheet View for: {} ---", self.song.title);
        println!("Applying Design Tokens: {:?}", self.tokens);
        
        // --- Simulation of Sheet Rendering Logic ---
        println!("\n[Sheet Layout: 1440x900]");
        println!("Sidebar (Left): Hidden (or collapsed)");
        println!("SongHeader (Top): Applying bg/panel and elevation/header.");
        println!("Sheet Area (Main Content): Applying bg/default and max-width 820px.");
        
        println!("\n--- Song Content ---");
        println!("Title: {} by {}", self.song.title, self.song.artist);
        
        println!("\n[Verse 1]");
        println!("C        G              Am      F");
        println!("When I   find my        self    in times of trouble");
        println!("C        G        F        C");
        println!("Mother Mary comes   to me");
        
        println!("\n[Chorus]");
        println!("Am     C/G   F      C        ");
        println!("Let it be,   let it be...");

        println!("\n--- End of Sheet ---");
    }
}