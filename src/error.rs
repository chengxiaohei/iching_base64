#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    InvalidHexagram { pos: usize, char: char },
    InvalidLength,
    InvalidPadding,
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::InvalidHexagram { pos, char } => {
                write!(f, "Invalid hexagram '{}' at position {}", char, pos)
            }
            DecodeError::InvalidLength => {
                write!(f, "Invalid input length for I Ching base64 decoding")
            }
            DecodeError::InvalidPadding => {
                write!(f, "Invalid padding in input")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = DecodeError::InvalidHexagram { pos: 5, char: 'A' };
        assert_eq!(format!("{}", err), "Invalid hexagram 'A' at position 5");

        let err = DecodeError::InvalidLength;
        assert_eq!(format!("{}", err), "Invalid input length for I Ching base64 decoding");

        let err = DecodeError::InvalidPadding;
        assert_eq!(format!("{}", err), "Invalid padding in input");
    }
}
