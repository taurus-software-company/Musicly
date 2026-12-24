// src/domain/song.rs

use super::chord::Chord;

#[derive(Debug, Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub key: String, // e.g., "C Major"
    pub chords: Vec<Chord>,
    pub sheet_lines: Vec<SheetLine>, // Will be defined later
}

impl Song {
    pub fn new(title: String, artist: String, key: String, chords: Vec<Chord>) -> Self {
        Song {
            title,
            artist,
            key,
            chords,
            sheet_lines: Vec::new(),
        }
    }
}

// Placeholder for SheetLine, which will be defined in a later file
#[derive(Debug, Clone)]
pub struct SheetLine;
