use crate::chunk::Chunk;
use std::fmt;
use std::fmt::{Display, Formatter};

pub struct Png {
    header: [u8; 8],
    chunks: Vec<Chunk>,
}

impl Png {
    const STANDARD_HEADER: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

    pub fn from_chunks(chunks: Vec<Chunk>) -> Self {
        Self {
            header: Self::STANDARD_HEADER,
            chunks,
        }
    }

    pub fn append_chunk(&mut self, chunk: Chunk) {
        self.chunks.push(chunk);
    }

    pub fn remove_first_chunk(&mut self, chunk_type: &str) -> Result<Chunk, &'static str> {
        let index = self
            .chunks
            .iter()
            .position(|chunk| chunk.chunk_type().to_string() == chunk_type)
            .ok_or("Chunk not found")?;
        Ok(self.chunks.remove(index))
    }

    pub fn header(&self) -> &[u8; 8] {
        &self.header
    }

    pub fn chunks(&self) -> &[Chunk] {
        &self.chunks
    }

    pub fn chunk_by_type(&self, chunk_type: &str) -> Option<&Chunk> {
        self.chunks
            .iter()
            .find(|chunk| chunk.chunk_type().to_string() == chunk_type)
    }

    pub fn as_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::from(self.header);
        bytes.extend(
            self.chunks
                .iter()
                .flat_map(|chunk| chunk.as_bytes())
                .collect::<Vec<u8>>(),
        );
        bytes
    }
}

impl TryFrom<&[u8]> for Png {
    type Error = &'static str;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        if value.len() < 8 {
            return Err("PNG data is too short");
        }

        let header: [u8; 8] = value[0..8].try_into().unwrap();
        if header != Self::STANDARD_HEADER {
            return Err("PNG header is invalid");
        }

        let mut chunks = Vec::new();
        let mut index = 8;

        while index < value.len() {
            let length_bytes: [u8; 4] = value[index..index + 4].try_into().unwrap();
            let length = u32::from_be_bytes(length_bytes) as usize;
            let chunk_end = index + 4 + 4 + length + 4;
            if chunk_end > value.len() {
                return Err("PNG chunk is too long");
            }

            let chunk_bytes = &value[index..chunk_end];
            let chunk = Chunk::try_from(chunk_bytes)?;
            chunks.push(chunk);
            index = chunk_end;
        }
        Ok(Self {
            header: Self::STANDARD_HEADER,
            chunks,
        })
    }
}

impl Display for Png {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "PNG:")?;
        for chunk in self.chunks.iter() {
            writeln!(f, "{}", chunk)?;
        }
        Ok(())
    }
}
