use crate::chunk_type::ChunkType;
use crc::{Algorithm, Crc};
use std::fmt::{self, Display, Formatter};
use std::string::FromUtf8Error;

const CRC_32_POLY: u32 = 0x04c11db7;
const CRC_32_ALGO: Algorithm<u32> = Algorithm {
    poly: CRC_32_POLY,
    init: 0xffffffff,
    refin: true,
    refout: true,
    xorout: 0xffffffff,
    check: 0xcbf43926,
    residue: 0,
    width: 32,
};

#[derive(Clone)]
pub struct Chunk {
    length: u32,
    chunk_type: ChunkType,
    data: Vec<u8>,
    crc: u32,
}

impl Chunk {
    pub fn new(chunk_type: ChunkType, data: Vec<u8>) -> Self {
        let length = data.len() as u32;
        let crc_content = chunk_type
            .bytes()
            .iter()
            .chain(data.iter())
            .copied()
            .collect::<Vec<u8>>();
        let crc_calculator = Crc::<u32>::new(&CRC_32_ALGO);
        let crc = crc_calculator.checksum(&crc_content);
        Self {
            length,
            chunk_type,
            data,
            crc,
        }
    }

    pub fn data_as_string(&self) -> Result<String, FromUtf8Error> {
        String::from_utf8(self.data.clone())
    }

    pub fn as_bytes(&self) -> Vec<u8> {
        let total_len = 4 + 4 + self.data.len() + 4;
        let mut bytes = Vec::with_capacity(total_len);
        bytes.extend(self.length.to_be_bytes());
        bytes.extend(self.chunk_type.bytes());
        bytes.extend(self.data.as_slice());
        bytes.extend(self.crc.to_be_bytes());
        bytes
    }

    pub fn length(&self) -> u32 {
        self.length
    }

    pub fn chunk_type(&self) -> &ChunkType {
        &self.chunk_type
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn crc(&self) -> u32 {
        self.crc
    }
}

impl TryFrom<&[u8]> for Chunk {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        if value.len() < 12 {
            return Err("Chunk data is too short");
        }

        let chunk_type_bytes: [u8; 4] = value[4..8].try_into().unwrap();
        let chunk_type = ChunkType::try_from(chunk_type_bytes)?;
        let data = value[8..value.len() - 4].to_vec();
        let crc_bytes: [u8; 4] = value[value.len() - 4..].try_into().unwrap();
        let crc = u32::from_be_bytes(crc_bytes);
        let chunk = Self::new(chunk_type, data);
        if chunk.crc != crc {
            return Err("CRC does not match");
        }

        Ok(chunk)
    }
}

impl Display for Chunk {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "ChunkType:{}", self.chunk_type)
    }
}
