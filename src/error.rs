#[derive(Debug)]
pub enum MusiclyError {
    ConfigError(String),
    AudioError(String),
    ParsingError(String),
    AiError(String),
    IoError(String),
    Other(String),
}

impl std::fmt::Display for MusiclyError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MusiclyError::ConfigError(msg) => write!(f, "Configuration Error: {}", msg),
            MusiclyError::AudioError(msg) => write!(f, "Audio Error: {}", msg),
            MusiclyError::ParsingError(msg) => write!(f, "Parsing Error: {}", msg),
            MusiclyError::AiError(msg) => write!(f, "AI Service Error: {}", msg),
            MusiclyError::IoError(msg) => write!(f, "I/O Error: {}", msg),
            MusiclyError::Other(msg) => write!(f, "Other Error: {}", msg),
        }
    }
}

impl std::error::Error for MusiclyError {}