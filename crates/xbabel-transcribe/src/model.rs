//! The two ggml whisper.cpp models the **Hub** knows, with their fixed hashes.

/// A speech model the user can choose in **Settings** «Transkription».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TranscriptModel {
    /// «Schnell»: ggml `small`, q5_1.
    Fast,
    /// «Genau»: ggml `large-v3-turbo`, q5_0.
    Accurate,
}

impl TranscriptModel {
    /// Every known model, in **Settings** order.
    pub const ALL: [Self; 2] = [Self::Fast, Self::Accurate];

    /// Stable id stored in the **Hub** configuration.
    pub fn id(self) -> &'static str {
        match self {
            Self::Fast => "small-q5_1",
            Self::Accurate => "large-v3-turbo-q5_0",
        }
    }

    /// The model for a stored id. An unknown id is no model.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|model| model.id() == id)
    }

    /// File name in the whisper.cpp Hugging Face repository.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Fast => "ggml-small-q5_1.bin",
            Self::Accurate => "ggml-large-v3-turbo-q5_0.bin",
        }
    }

    /// Lower-case hex SHA-256 of the file in `ggerganov/whisper.cpp` on Hugging Face.
    pub fn sha256(self) -> &'static str {
        match self {
            Self::Fast => "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
            Self::Accurate => "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
        }
    }

    /// File size in MB (10^6 bytes), rounded, as **Settings** shows it.
    pub fn size_mb(self) -> u32 {
        match self {
            Self::Fast => 190,
            Self::Accurate => 574,
        }
    }
}
