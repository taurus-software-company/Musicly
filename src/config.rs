// src/config.rs

pub struct Config {
    pub api_key: Option<String>,
    pub audio_device: Option<String>,
    pub log_level: String,
    pub log_level_str: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            api_key: None,
            audio_device: None,
            log_level: "INFO".to_string(),
            log_level_str: "INFO".to_string(),
        }
    }
}

// Placeholder for Error Reporting System
pub struct ErrorReporter;

impl ErrorReporter {
    /// Simulates showing a user-friendly error notification (Toast).
    pub fn report_error(error: &crate::error::MusiclyError) {
        eprintln!("\n[ERROR UX]: A critical error occurred! Details: {}", error);
        // In a real application, this would trigger a Dioxus/UI notification system.
    }
}