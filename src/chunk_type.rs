use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

#[derive(Clone, PartialEq)]
pub struct ChunkType([u8; 4]);

impl ChunkType {
    const CHUNK_CASE_BIT_MASK: u8 = 0b0010_0000;

    pub fn bytes(&self) -> [u8; 4] {
        self.0
    }

    pub fn is_valid(&self) -> bool {
        self.is_reserved_bit_valid() && self.0.iter().all(|&b| b.is_ascii_alphabetic())
    }

    pub fn is_critical(&self) -> bool {
        (self.0[0] & Self::CHUNK_CASE_BIT_MASK) == 0
    }

    pub fn is_public(&self) -> bool {
        (self.0[1] & Self::CHUNK_CASE_BIT_MASK) == 0
    }

    pub fn is_reserved_bit_valid(&self) -> bool {
        (self.0[2] & Self::CHUNK_CASE_BIT_MASK) == 0
    }

    pub fn is_safe_to_copy(&self) -> bool {
        (self.0[3] & Self::CHUNK_CASE_BIT_MASK) == 1
    }
}

impl TryFrom<[u8; 4]> for ChunkType {
    type Error = &'static str;

    fn try_from(value: [u8; 4]) -> Result<Self, Self::Error> {
        if value.iter().all(|&b| b.is_ascii_alphabetic()) {
            Ok(Self(value))
        } else {
            Err("ChunkType must be alphabetic")
        }
    }
}

impl FromStr for ChunkType {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() != 4 {
            return Err("ChunkType string must be 4 characters long");
        }

        let bytes: [u8; 4] = s.as_bytes().try_into().unwrap();
        Self::try_from(bytes)
    }
}

impl Display for ChunkType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let bytes = self.bytes();
        for b in bytes.iter() {
            write!(f, "{}", *b as char)?;
        }
        Ok(())
    }
}
