use std::str::FromStr;
use std::ops::{Deref, DerefMut};

use crate::Error;
use crate::types::{BitBase, ByteChunk};
use crate::traits::VecSequence;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NucSeq<T>(Vec<T>);

impl<T> NucSeq<T> {
    pub fn new(v: Vec<T>) -> Self {
        NucSeq(v)
    }
}

impl<T> Deref for NucSeq<T> {
    type Target = Vec<T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for NucSeq<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

// Vec<ByteChunk>
impl VecSequence for NucSeq<ByteChunk> {
    type Elem = crate::types::ByteChunk;

    fn char_len(&self) -> usize {
        self.0.iter().map(|chunk| chunk.len()).sum()
    }

    fn elems(&self) -> &[Self::Elem] {
        &self.0
    }

    fn elems_mut(&mut self) -> &mut [Self::Elem] {
        &mut self.0
    }

    fn as_ascii_bytes(&self) -> Vec<u8> {
        // Interpret bases as ASCII bytes (A/C/G/T). Do NOT emit packed values here.
        self.0
            .iter()
            .flat_map(|&chunk| chunk.into_iter().map(u8::from))
            .collect()
    }

    fn as_chars(&self) -> Vec<char> {
        // self.0.iter()
        //     .flat_map(|&chunk| {
        //         let v: Vec<char> = chunk.into();  // Assume ASCII uppercase string
        //         v
        //     })
        //     .collect()
        self.0.iter()
            .flat_map(|chunk| 
                chunk.into_iter().map(|b| char::from(b))
            )
            .collect()
    }

    fn as_alphabet_indices(&self) -> Vec<usize> {
        // self.0.iter()
        //     .flat_map(|&chunk| {
        //         let v: Vec<usize> = chunk.into();  // Convert ByteChunk to Vec<usize>
        //         v
        //     })
        //     .collect()
        self.0.iter()
            .flat_map(|chunk| 
                chunk.into_iter().map(|b| usize::from(b))
            )
            .collect()
    }

    fn compare_range(
        &self,
        other: &Self,
        range: std::ops::Range<usize>,
        other_range: std::ops::Range<usize>,
    ) -> Result<bool, Error> {
        if range.end > self.char_len() || other_range.end > other.char_len() {
            return Err(Error::RangeOutOfBounds { start: range.start, end: range.end, seq_len: self.char_len() });
        }
        else if (range.end - range.start) != (other_range.end - other_range.start) {
            return Err(Error::UnequalLengthRanges { len1: range.end - range.start, len2: other_range.end - other_range.start });
        }

        // Directly compare raw u8 twobit values from ByteChunks
        // Convert character ranges to ByteChunk indices and offsets
        // Zip through both sequences' chunks and compare relevant bits

        let self_chunk_start = range.start / 3;
        let other_chunk_start = other_range.start / 3;
        // Convert only the relevant chunks to u8 vectors for comparison
        let self_bytes = self.0[self_chunk_start..]
            .iter()
            .flat_map(|chunk| chunk.into_iter().map(u8::from))
            .take(range.end - range.start)
            .collect::<Vec<u8>>();
        let other_bytes = other.0[other_chunk_start..]
            .iter()
            .flat_map(|chunk| chunk.into_iter().map(u8::from))
            .take(other_range.end - other_range.start)
            .collect::<Vec<u8>>();
        for (b1, b2) in self_bytes.iter().zip(other_bytes.iter()) {
            if b1 != b2 {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl FromStr for NucSeq<ByteChunk> {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chunks = Vec::with_capacity(s.len() / 3 + 1);
        let mut temp = String::new();

        for c in s.chars() {
            if !c.is_ascii_alphabetic() {
                return Err(Error::InvalidBase(c));
            }
            temp.push(c.to_ascii_uppercase());
            if temp.len() == 3 {
                let chunk = ByteChunk::try_from(temp.as_str())?;
                chunks.push(chunk);
                temp.clear();
            }
        }

        if !temp.is_empty() {
            let chunk = ByteChunk::try_from(temp.as_str())?;
            chunks.push(chunk);
        }

        Ok(NucSeq(chunks))
    }
}

// Vec<u8>, ASCII bytes
impl VecSequence for NucSeq<u8> {
    type Elem = u8;

    fn char_len(&self) -> usize {
        self.0.len()
    }

    fn elems(&self) -> &[Self::Elem] {
        &self.0
    }

    fn elems_mut(&mut self) -> &mut [Self::Elem] {
        &mut self.0
    }

    fn as_ascii_bytes(&self) -> Vec<u8> {
        self.0.iter().map(|&b| {
            match b {
                b'A' | b'C' | b'G' | b'T' => b,
                // Panic on invalid byte values
                _ => unreachable!("Invalid byte value in NucSeq<u8>"),
            }
        }).collect()
    }

    fn as_chars(&self) -> Vec<char> {
        self.0.iter().map(|&b| b as char).collect()
    }
    
    fn as_alphabet_indices(&self) -> Vec<usize> {
        self.0.iter().map(|&b| {
            let base = BitBase::try_from(b).expect("Invalid ASCII character for BitBase");
            usize::from(base)
        }).collect()
    }

    fn set_elements(&mut self, start: usize, seq: Vec<Self::Elem>) -> Result<(), Error> {
        let end = (start + seq.len()).min(self.0.len());
        for (i, &b) in seq.iter().enumerate().take(end - start) {
            let valid_byte = match b {
                b'A' | b'C' | b'G' | b'T' => b,
                _ => return Err(Error::InvalidInput(format!("Invalid byte value {} in NucSeq<u8>", b))),
            };
            self.0[start + i] = valid_byte;
        }
        Ok(())
    }
}

impl FromStr for NucSeq<u8> {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut bytes = Vec::with_capacity(s.len());
        for c in s.chars() {
            if !c.is_ascii_alphabetic() {
                return Err(Error::InvalidBase(c));
            }
            let upper_c = c.to_ascii_uppercase();
            let byte = BitBase::try_from(upper_c)?
                .into();
            bytes.push(byte);
        }
        Ok(NucSeq(bytes))
    }
}

// Vec<usize>
impl VecSequence for NucSeq<usize> {
    type Elem = usize;

    fn char_len(&self) -> usize {
        self.0.len()
    }

    fn elems(&self) -> &[Self::Elem] {
        &self.0
    }

    fn elems_mut(&mut self) -> &mut [Self::Elem] {
        &mut self.0
    }

    fn as_ascii_bytes(&self) -> Vec<u8> {
        self.0.iter().map(|&idx| {
            match idx {
                0 => b'A',
                1 => b'C',
                2 => b'G',
                3 => b'T',
                // Panic on invalid indices
                _ => unreachable!("Invalid index in NucSeq<usize>"),
            }
        }).collect()
    }

    fn as_chars(&self) -> Vec<char> {
        self.as_ascii_bytes().iter().map(|&b| b as char).collect()
    }

    fn as_alphabet_indices(&self) -> Vec<usize> {
        self.0.clone()
    }
}

impl FromStr for NucSeq<usize> {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut indices = Vec::with_capacity(s.len());
        for c in s.chars() {
            if !c.is_ascii_alphabetic() {
                return Err(Error::InvalidBase(c));
            }
            let upper_c = c.to_ascii_uppercase();
            let idx = BitBase::try_from(upper_c)?
                .into();
            indices.push(idx);
        }
        Ok(NucSeq(indices))
    }
}

// Vec<char>
impl VecSequence for NucSeq<char> {
    type Elem = char;

    fn char_len(&self) -> usize {
        self.0.len()
    }

    fn elems(&self) -> &[Self::Elem] {
        &self.0
    }

    fn elems_mut(&mut self) -> &mut [Self::Elem] {
        &mut self.0
    }

    fn as_ascii_bytes(&self) -> Vec<u8> {
        self.0.iter().map(|&c| c as u8).collect()
    }

    fn as_chars(&self) -> Vec<char> {
        self.0.clone()
    }
    
    fn as_alphabet_indices(&self) -> Vec<usize> {
        self.0.iter().map(|&c| {
            match c {
                'A' => 0,
                'C' => 1,
                'G' => 2,
                'T' => 3,
                // Panic on invalid characters
                _ => unreachable!("Invalid character in NucSeq<char>"),
            }
        }).collect()
    }
    
    fn set_elements(&mut self, start: usize, seq: Vec<Self::Elem>) -> Result<(), Error> {
        let end = (start + seq.len()).min(self.0.len());
        for (i, &c) in seq.iter().enumerate().take(end - start) {
            match c {
                'A' | 'C' | 'G' | 'T' => self.0[start + i] = c,
                _ => return Err(Error::InvalidBase(c)),
            }
        }
        Ok(())
    }

}

impl FromStr for NucSeq<char> {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = Vec::with_capacity(s.len());
        for c in s.chars() {
            if !c.is_ascii_alphabetic() {
                return Err(Error::InvalidBase(c));
            }
            chars.push(c.to_ascii_uppercase());
        }
        Ok(NucSeq(chars))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nucseq_bytechunk_as_ascii_bytes() {
        let s = "ACGTAC";
        let seq = NucSeq::<ByteChunk>::from_str(s).unwrap();
        let bytes = seq.as_ascii_bytes();
        assert_eq!(bytes, b"ACGTAC");
    }

    #[test]
    fn nucseq_bytechunk_as_chars() {
        let s = "ACG";
        let seq = NucSeq::<ByteChunk>::from_str(s).unwrap();
        let chars = seq.as_chars();
        assert_eq!(chars, vec!['A', 'C', 'G']);
    }

    #[test]
    fn nucseq_u8_fromstr_ascii_and_indices() {
        let s = "TGCA";
        let seq = NucSeq::<u8>::from_str(s).unwrap();
        assert_eq!(seq.as_ascii_bytes(), b"TGCA");
        assert_eq!(seq.as_chars(), vec!['T', 'G', 'C', 'A']);
        assert_eq!(seq.as_alphabet_indices(), vec![3, 2, 1, 0]);
    }

    #[test]
    #[should_panic]
    fn nucseq_u8_invalid_numeric_bytes_panic_on_ascii_bytes() {
        // Construct directly with invalid bytes (non-ASCII bases) should panic on as_ascii_bytes
        let seq = NucSeq::<u8>::new(vec![0u8, 1u8, 2u8]);
        let _ = seq.as_ascii_bytes();
    }

    #[test]
    fn nucseq_usize_fromstr_and_ascii() {
        let s = "ACGT";
        let seq = NucSeq::<usize>::from_str(s).unwrap();
        assert_eq!(seq.as_ascii_bytes(), b"ACGT");
        assert_eq!(seq.as_alphabet_indices(), vec![0, 1, 2, 3]);
    }
}
