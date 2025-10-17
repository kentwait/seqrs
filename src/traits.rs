use crate::errors::Error;

/// Facade trait for character or enum types that can be represented as bytes.
pub trait ByteCharacter{
    /// Convert the character to its raw byte representation.
    fn to_raw_byte(&self) -> u8;

    /// Convert the character to its ASCII byte representation.
    fn to_ascii_byte(&self) -> u8;

    /// Convert a raw byte to the character representation.
    fn from_raw_byte(byte: u8) -> Self;

    /// Convert an ASCII byte to the character representation.
    fn from_ascii_byte(byte: u8) -> Self;
}


/// Facade trait for sequences backed by a Vec-like newtype where the element
/// type may be `u8`, `char` or `crate::types::ByteChunk`.
///
/// This trait provides convenience adapters so callers don't need to know the
/// concrete storage type. Implementors are expected to provide methods to
/// access the underlying element slice and convert elements to/from the
/// alphabet index representation used throughout the crate.
pub trait VecSequence {
    /// Underlying element type (previously `Elem`). Renamed to `Base` to
    /// emphasise that elements represent bases in storage.
    type Elem: PartialEq + Copy;

    /// Number of characters (bases) in the sequence.
    fn char_len(&self) -> usize;

    /// Return an immutable view of the underlying element buffer.
    /// 
    /// Each element may represent one or more bases depending on the
    /// implementation.
    /// 
    /// For example, a `Vec<u8>` or `Vec<char>` will have one base per element,
    /// while a `Vec<ByteChunk>` may have 1-3 bases per element.
    fn elems(&self) -> &[Self::Elem];

    /// Mutable view of the underlying element buffer.
    fn elems_mut(&mut self) -> &mut [Self::Elem];
    
    /// Returns the sequence as a vector of ASCII bytes (u8 values).
    /// The returned bytes correspond to the ASCII representation of
    /// each base in the sequence.
    fn as_ascii_bytes(&self) -> Vec<u8>;

    /// Returns the sequence as a vector of `char` values.
    fn as_chars(&self) -> Vec<char> {
        self.as_ascii_bytes().iter().map(|&b| b as char).collect()
    }

    /// Returns the sequence as a vector of alphabet indices (usize values).
    /// The returned indices correspond to the position of each base in the
    /// sequence's alphabet.
    fn as_alphabet_indices(&self) -> Vec<usize>;

    /// Set a contiguous range of the sequence inplace, consuming the provided
    /// vector of elements.
    fn set_elements(&mut self, start: usize, seq: Vec<Self::Elem>) -> Result<(), Error> {
        let end = start + seq.len();
        for (i, &elem) in seq.iter().enumerate().take(end - start) {
            self.elems_mut()[start + i] = elem;
        }
        Ok(())
    }

    /// Compare a range of characters between this sequence and another sequence
    /// of the same type.
    /// Returns `Ok(true)` if the elements in the specified range are equal,
    /// `Ok(false)` if they differ, or an `Error` if the range is invalid for
    /// either sequence.
    /// 
    /// For packed character representations (e.g., `ByteChunk`), this method should
    /// correctly handle comparisons between partial elements.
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

        for i in 0..(range.end - range.start) {
            let self_char = self.as_ascii_bytes()[range.start + i];
            let other_char = other.as_ascii_bytes()[other_range.start + i];
            if self_char != other_char {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

