use std::{fmt, error, num};

/// Errors that can occur in this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    // Generic errors:
    /// Parse error when converting from string to a specific type.
    ParseError(String),
    /// Generic invalid input with a message (e.g. value out of range)
    InvalidInput(String),
    
    // Base errors:
    /// A character which does not represent A/C/G/T.
    InvalidBase(char),
    /// A byte which does not represent A/C/G/T.
    InvalidBaseByte(u8),
    /// A usize (alphabet index) which does not represent A/C/G/T.
    InvalidBaseUsize(usize),
    /// A provided chunk had an invalid length (> 4).
    InvalidChunkLength(usize),

    // Range errors:
    // A provided range was greater than the sequence length.
    RangeOutOfBounds { start: usize, end: usize, seq_len: usize },
    // The two ranges provided were of unequal length.
    UnequalLengthRanges { len1: usize, len2: usize },
    // Catch-all for invalid range specifications.
    InvalidRange,

}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::ParseError(s) => write!(f, "parse error: {}", s),
            Error::InvalidInput(s) => write!(f, "Invalid input: {}", s),
            Error::InvalidBase(c) => write!(f, "Invalid base character: {}", c),
            Error::InvalidBaseByte(b) => write!(f, "Invalid base byte: {}", b),
            Error::InvalidBaseUsize(u) => write!(f, "Invalid base index: {}", u),
            Error::InvalidChunkLength(len) => write!(f, "Invalid chunk length: {}", len),
            Error::RangeOutOfBounds { start, end, seq_len } => write!(f, "Range out of bounds: {}..{} (sequence length: {})", start, end, seq_len),
            Error::UnequalLengthRanges { len1, len2 } => write!(f, "Unequal length ranges: {} vs {}", len1, len2),
            Error::InvalidRange => write!(f, "Invalid range specified"),
        }
    }
}

impl error::Error for Error {}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::InvalidInput(s)
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Error::InvalidInput(s.to_string())
    }
}

impl From<num::ParseFloatError> for Error {
    fn from(e: num::ParseFloatError) -> Self {
        Error::ParseError(e.to_string())
    }
}
