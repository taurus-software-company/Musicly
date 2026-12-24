// src/parser/chordpro_parser.rs

use crate::domain::chord::Chord;

/// Simulates parsing a ChordPro string into a vector of Chord objects.
///
/// In a real implementation, this function would handle complex ChordPro syntax
/// (e.g., chord names, velocities, rhythmic information).
pub fn parse_chordpro(chordpro_text: &str) -> Result<Vec<Chord>, String> {
    let mut chords = Vec::new();

    if chordpro_text.is_empty() {
        return Ok(chords);
    }

    // --- Mock Parsing Logic ---
    // Simple mock: split by comma and attempt to create a chord.
    for line in chordpro_text.lines() {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            continue;
        }

        // Example format: "C4,Major"
        if let Some((note_part, quality_part)) = trimmed_line.split_once(',') {
            let root_note = note_part.trim().to_string();
            let quality = quality_part.trim().to_string();
            let octave = 4; // Mock octave for simplicity
            
            // Basic validation to ensure we have something to process
            if !root_note.is_empty() && !quality.is_empty() {
                chords.push(Chord::new(root_note, quality, octave));
            }
        }
    }
    // --- End Mock Parsing Logic ---

    if chords.is_empty() && !chordpro_text.trim().is_empty() {
        return Err("Failed to parse any valid chords from the input text.".to_string());
    }

    Ok(chords)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_chord() {
        let input = "C4,Major\nF4,Minor7";
        let result = parse_chordpro(input).expect("Parsing should succeed for simple input");
        
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].root_note, "C4");
        assert_eq!(result[0].quality, "Major");
        assert_eq!(result[1].root_note, "F4");
        assert_eq!(result[1].quality, "Minor7");
    }

    #[test]
    fn test_parse_empty_input() {
        let input = "";
        let result = parse_chordpro(input).expect("Parsing should succeed for empty input");
        assert!(result.is_empty());
    }

    #[test]
    fn test_parse_invalid_input() {
        // Input that doesn't match the mock format
        let input = "This is not a chord\nC4"; 
        let result = parse_chordpro(input);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to parse any valid chords"));
    }
}