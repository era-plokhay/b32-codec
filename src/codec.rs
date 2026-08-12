use std::fmt;

const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    InvalidCharacter(char),
    InvalidLength,
    InvalidPadding,
    NonZeroTrailingBits,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCharacter(ch) => write!(f, "invalid base32 character: {ch:?}"),
            Self::InvalidLength => write!(f, "invalid base32 length"),
            Self::InvalidPadding => write!(f, "invalid base32 padding"),
            Self::NonZeroTrailingBits => write!(f, "non-zero trailing bits"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode(data: &[u8], padding: bool) -> String {
    let mut out = String::new();

    for chunk in data.chunks(5) {
        let mut bit_buffer: u32 = 0;
        let mut bit_count: u32 = 0;

        for &byte in chunk {
            bit_buffer = (bit_buffer << 8) | u32::from(byte);
            bit_count += 8;

            while bit_count >= 5 {
                bit_count -= 5;
                let index = ((bit_buffer >> bit_count) & 0x1f) as usize;
                out.push(ALPHABET[index] as char);
            }

            if bit_count == 0 {
                bit_buffer = 0;
            } else {
                bit_buffer &= (1u32 << bit_count) - 1;
            }
        }

        if bit_count > 0 {
            let index = ((bit_buffer << (5 - bit_count)) & 0x1f) as usize;
            out.push(ALPHABET[index] as char);
        }

        if padding {
            while out.len() % 8 != 0 {
                out.push('=');
            }
        }
    }

    out
}

fn decode_char(ch: char) -> Result<u8, DecodeError> {
    match ch.to_ascii_uppercase() {
        'A'..='Z' => Ok((ch.to_ascii_uppercase() as u8) - b'A'),
        '2'..='7' => Ok((ch as u8) - b'2' + 26),
        other => Err(DecodeError::InvalidCharacter(other)),
    }
}

pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    let mut out = Vec::new();
    let mut bit_buffer: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut data_chars = 0usize;
    let mut pad_count = 0usize;
    let mut saw_padding = false;

    for ch in input.chars() {
        if ch.is_ascii_whitespace() {
            continue;
        }
        if ch == '=' {
            saw_padding = true;
            pad_count += 1;
            continue;
        }
        if saw_padding {
            return Err(DecodeError::InvalidPadding);
        }

        let value = decode_char(ch)?;
        data_chars += 1;
        bit_buffer = (bit_buffer << 5) | u32::from(value);
        bit_count += 5;

        while bit_count >= 8 {
            bit_count -= 8;
            out.push((bit_buffer >> bit_count) as u8);
        }

        if bit_count == 0 {
            bit_buffer = 0;
        } else {
            bit_buffer &= (1u32 << bit_count) - 1;
        }
    }

    match data_chars % 8 {
        0 | 2 | 4 | 5 | 7 => {}
        _ => return Err(DecodeError::InvalidLength),
    }

    if bit_buffer != 0 {
        return Err(DecodeError::NonZeroTrailingBits);
    }

    if pad_count > 0 {
        let expected = (8 - (data_chars % 8)) % 8;
        if pad_count != expected || (data_chars + pad_count) % 8 != 0 {
            return Err(DecodeError::InvalidPadding);
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_known_values() {
        assert_eq!(encode(b"", true), "");
        assert_eq!(encode(b"f", true), "MY======");
        assert_eq!(encode(b"fo", true), "MZXQ====");
        assert_eq!(encode(b"foo", true), "MZXW6===");
        assert_eq!(encode(b"foob", true), "MZXW6YQ=");
        assert_eq!(encode(b"fooba", true), "MZXW6YTB");
        assert_eq!(encode(b"foobar", true), "MZXW6YTBOI======");
    }

    #[test]
    fn omits_padding_when_requested() {
        assert_eq!(encode(b"f", false), "MY");
        assert_eq!(encode(b"foobar", false), "MZXW6YTBOI");
    }

    #[test]
    fn decodes_padded_and_unpadded_input() {
        assert_eq!(decode("MZXW6===").unwrap(), b"foo");
        assert_eq!(decode("MZXW6").unwrap(), b"foo");
        assert_eq!(decode("mzxw6ytboi======").unwrap(), b"foobar");
    }

    #[test]
    fn ignores_ascii_whitespace() {
        assert_eq!(decode("MZXW 6===").unwrap(), b"foo");
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(decode("MZXW6="), Err(DecodeError::InvalidPadding));
        assert_eq!(decode("M"), Err(DecodeError::InvalidLength));
        assert_eq!(decode("MZ"), Err(DecodeError::NonZeroTrailingBits));
        assert_eq!(
            decode("MZXW6YT*"),
            Err(DecodeError::InvalidCharacter('*'))
        );
    }
}
