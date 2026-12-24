// tests/integration_test.rs

use musicly::domain::chord::Chord;
use musicly::domain::song::Song;
use musicly::parser::chordpro_parser;
use musicly::ai::mock_ai::MockAi;
use musicly::ai::provider::MusicAi;
use musicly::error::MusiclyError;

#[test]
fn test_full_ai_pipeline_success() -> Result<(), MusiclyError> {
    // 1. Setup Domain Data
    let chord1 = Chord::new("C4".to_string(), "Major".to_string(), 4);
    let chord2 = Chord::new("G4".to_string(), "Major".to_string(), 4);
    let song = Song::new(
        "Let It Be".to_string(),
        "The Beatles".to_string(),
        "C Major".to_string(),
        vec![chord1.clone(), chord2.clone()],
    );

    // 2. Setup Parser Input
    let chordpro_input = "C4,Major\nG4,Major";

    // 3. Parse (Phase 2 Check)
    let parsed_chords = chordpro_parser::parse_chordpro(chordpro_input)?;
    assert_eq!(parsed_chords.len(), 2, "Parser should correctly parse two chords.");

    // 4. Setup AI Provider (Phase 5 Check)
    let mock_ai = MockAi;
    let ai_provider: Box<dyn MusicAi> = Box::new(mock_ai);

    // 5. Run Analysis (Phase 5 Check)
    let insight = ai_provider.analyze(&song)?;

    // 6. Assert Results
    assert!(insight.analysis_summary.contains("Deterministic analysis"));
    assert_eq!(insight.difficulty_rating, "Beginner");

    Ok(())
}

#[test]
fn test_parsing_failure() {
    // Test case for expected parsing failure
    let chordpro_input = "This is not a chord\nC4"; 
    let result = chordpro_parser::parse_chordpro(chordpro_input);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Failed to parse any valid chords"));
}