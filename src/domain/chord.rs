// src/domain/chord.rs

#[derive(Debug, Clone, PartialEq)]
pub struct Chord {
    pub root_note: String, // e.g., "C4"
    pub quality: String,   // e.g., "Major", "Minor7", "Sus4"
    pub octave: u8,
}

impl Chord {
    pub fn new(root_note: String, quality: String, octave: u8) -> Self {
        Chord { root_note, quality, octave }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chord_creation() {
        let chord = Chord::new("C4".to_string(), "Major".to_string(), 4);
        assert_eq!(chord.root_note, "C4");
        assert_eq!(chord.quality, "Major");
        assert_eq!(chord.octave, 4);
    }
}