// src/design/components/song_card.rs

use crate::design::tokens::{ColorTokens, RadiusTokens, SpacingTokens, TypographyTokens, IconTokens, ElevationTokens};

/// A card representing a song in the library.
///
/// States: Default · Hover · Active
/// Styles: Fill → transparent (Default), Fill → bg/elevated (Hover/Active), Border → transparent (Default), Border → accent/35% (Active)
pub struct SongCard {
    pub icon: IconTokens,
    pub title: String,
    pub artist: String,
    pub is_active: bool,
}

impl SongCard {
    pub fn new(icon: IconTokens, title: String, artist: String, is_active: bool) -> Self {
        SongCard {
            icon,
            title,
            artist,
            is_active,
        }
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }
}

impl SongCard {
    pub fn default(icon: IconTokens, title: String, artist: String) -> Self {
        SongCard::new(icon, title, artist, false)
    }

    pub fn hover(&self) -> Self {
        SongCard {
            icon: self.icon.clone(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            is_active: true,
        }
    }

    pub fn active(&self) -> Self {
        SongCard {
            icon: self.icon.clone(),
            title: self.title.clone(),
            artist: self.artist.clone(),
            is_active: true,
        }
    }
}

// Note: In a real Dioxus app, this struct would likely implement a component trait.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let card = SongCard::default(
            IconTokens { size: 18, stroke: 1.8, cap: "round · Join: round" },
            "Let It Be".to_string(),
            "The Beatles".to_string()
        );
        assert!(!card.is_active());
    }

    #[test]
    fn test_hover_state() {
        let card = SongCard::default(
            IconTokens { size: 18, stroke: 1.8, cap: "round · Join: round" },
            "Let It Be".to_string(),
            "The Beatles".to_string()
        ).hover();
        assert!(card.is_active());
    }
}