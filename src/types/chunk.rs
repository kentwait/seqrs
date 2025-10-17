use crate::Error;
use crate::types::BitBase;

/// A packed chunk of up to three nucleotide bases stored in a single byte.
///
/// The two least-significant bits encode the number of bases (1..=3). The
/// remaining six bits encode up to three bases using 2 bits per base (A/C/G/T)
/// stored at offsets 2, 4 and 6. This compact representation is useful when
/// many short sequence chunks must be stored densely.
///
/// # Examples
///
/// Basic creation from a string slice:
///
/// ```rust
/// use centrevo::types::ByteChunk;
/// let chunk = ByteChunk::try_from("ACG").unwrap();
/// assert_eq!(chunk.len(), 3);
/// ```
#[derive(Debug, Clone, Copy, Eq)]
pub struct ByteChunk(u8);

impl ByteChunk {
    /// Minimum number of bases in a valid chunk (1).
    #[allow(dead_code)]
    const MIN_BASES: usize = 1;

    /// Maximum number of bases in a valid chunk (3).
    #[allow(dead_code)]
    const MAX_BASES: usize = 3;

    /// Return the number of bases stored in this chunk (1 to 3).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::ByteChunk;
    /// let c = ByteChunk::try_from("AC").unwrap();
    /// assert_eq!(c.len(), 2);
    /// ```
    #[inline(always)]
    pub fn len(&self) -> usize {
        (self.0 & 0b11) as usize
    }

    /// Return true if this chunk is empty (should not occur in valid sequences).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::ByteChunk;
    /// let empty = ByteChunk::from(0u8);
    /// assert!(empty.is_empty());
    /// let nonempty = ByteChunk::try_from("A").unwrap();
    /// assert!(!nonempty.is_empty());
    /// ```
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Get the base at the given index (0, 1, or 2), if it exists.
    #[inline(always)]
    fn get(&self, index: usize) -> Option<BitBase> {
        match index {
            0 if self.0 & 0b11 >= 1 => Some(BitBase::from_2bit((self.0 >> 2) & 0b11)),
            1 if self.0 & 0b11 >= 2 => Some(BitBase::from_2bit((self.0 >> 4) & 0b11)),
            2 if self.0 & 0b11 == 3 => Some(BitBase::from_2bit((self.0 >> 6) & 0b11)),
            _ => None,
        } 
    }

    /// Return the bases in this chunk as an array of `Option<BitBase>`.
    /// The array length is always 3, with `None` for unused slots.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::{ByteChunk, BitBase};
    /// let c = ByteChunk::try_from("AC").unwrap();
    /// assert_eq!(c.as_array(), [Some(BitBase::A), Some(BitBase::C), None]);
    /// ```
    pub fn as_array(&self) -> [Option<BitBase>; 3] {
        [
            self.get(0),
            self.get(1),
            self.get(2),
        ]
    }

    /// Return the first base in this chunk, if it exists.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::{ByteChunk, BitBase};
    /// let c = ByteChunk::try_from("ACG").unwrap();
    /// assert_eq!(c.first(), Some(BitBase::A));
    /// ```
    pub fn first(&self) -> Option<BitBase> {
        self.get(0)
    }

    /// Return the second base in this chunk, if it exists.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::{ByteChunk, BitBase};
    /// let c = ByteChunk::try_from("ACG").unwrap();
    /// assert_eq!(c.second(), Some(BitBase::C));
    /// ```
    pub fn second(&self) -> Option<BitBase> {
        self.get(1)
    }

    /// Return the third base in this chunk, if it exists.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::{ByteChunk, BitBase};
    /// let c = ByteChunk::try_from("ACG").unwrap();
    /// assert_eq!(c.third(), Some(BitBase::G));
    /// ```
    pub fn third(&self) -> Option<BitBase> {
        self.get(2)
    }

    /// Return a reference to the raw packed u8 representation of this chunk.
    #[inline(always)]
    pub fn raw(&self) -> &u8 {
        &self.0
    }

    /// Return a mutable reference to the raw packed u8 representation of this chunk.
    #[inline(always)]
    pub fn raw_mut(&mut self) -> &mut u8 {
        &mut self.0
    }

    /// Check the length of the input sequence.
    fn check_len<T, U: AsRef<[T]>>(s: U) -> Result<usize, Error> {
        let len = s.as_ref().len();
        if len == 0 || len > 3 {
            Err(Error::InvalidChunkLength(len))
        } else {
            Ok(len)
        }
    }

    /// Create a packed chunk from an ASCII byte slice of length 1 to 3.
    ///
    /// Notes:
    /// - The input slice `s` is interpreted as ASCII nucleotide bytes (A/C/G/T, case-insensitive),
    ///   not as packed 2-bit values.
    /// - This function is used by `TryFrom<&[u8]>` and performs per-byte validation via
    ///   `BitBase::try_from`.
    /// - To work with packed 2-bit bytes, use `From<u8>`/`Into<u8>` on `ByteChunk` instead.
    ///
    /// Returns an error if any base is invalid and assumes length has already been validated.
    fn create_chunk(s: &[u8], len: usize) -> Result<u8, <ByteChunk as TryFrom<&[u8]>>::Error> {
        let mut chunk: u8 = (len as u8) & 0b11;
        for (i, &b) in s.iter().enumerate() {
            let base = BitBase::try_from(b)?;
            chunk |= base.twobit() << (2 + i * 2);
        }
        Ok(chunk)
    }
}

// impl Deref for ByteChunk {
//     type Target = u8;

//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }

// impl DerefMut for ByteChunk {
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         &mut self.0
//     }
// }

impl PartialEq for ByteChunk {
    fn eq(&self, other: &Self) -> bool {
        // Compare the packed u8 representations directly
        self.0 == other.0
    }
}

impl TryFrom<&[u8]> for ByteChunk {
    type Error = Error;

    /// Convert a byte slice of length 1 to 3 into a ByteChunk.
    ///
    /// The input bytes are interpreted as ASCII nucleotide characters (A/C/G/T, case-insensitive),
    /// not as packed 2-bit values. To work with packed bytes, use `From<u8>`/`Into<u8>` on
    /// `ByteChunk` directly.
    /// Returns an error if the input is empty, longer than 3, or contains invalid bases.
    fn try_from(s: &[u8]) -> Result<Self, Self::Error> {
        let len = Self::check_len(s)?;
        let chunk = Self::create_chunk(s, len)?;
        Ok(ByteChunk(chunk))
    }
}

impl TryFrom<&[usize]> for ByteChunk {
    type Error = Error;

    /// Convert a slice of usize (alphabet indices) of length 1 to 3 into a ByteChunk.
    ///
    /// Returns an error if the input is empty, longer than 3, or contains invalid bases.
    fn try_from(s: &[usize]) -> Result<Self, Self::Error> {
        let len = Self::check_len(s)?;
        let mut chunk: u8 = (len as u8) & 0b11;
        for (i, &idx) in s.iter().enumerate() {
            let base = BitBase::try_from(idx)?;
            chunk |= base.twobit() << (2 + i * 2);
        }
        Ok(ByteChunk(chunk))
    }
}

impl TryFrom<&str> for ByteChunk {
    type Error = Error;

    /// Convert a string slice of length 1 to 3 into a ByteChunk.
    ///
    /// Returns an error if the input is empty, longer than 3, or contains invalid bases.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::ByteChunk;
    /// let c = ByteChunk::try_from("ACG").unwrap();
    /// assert_eq!(c.len(), 3);
    /// ```
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let len = Self::check_len(s)?;
        let chunk = Self::create_chunk(s.as_bytes(), len)?;
        Ok(ByteChunk(chunk))
    }
}

impl TryFrom<&[char]> for ByteChunk {
    type Error = Error;

    /// Convert a slice of char of length 1 to 3 into a ByteChunk.
    ///
    /// Returns an error if the input is empty, longer than 3, or contains invalid bases.
    fn try_from(s: &[char]) -> Result<Self, Self::Error> {
        let len = Self::check_len(s)?;
        let mut chunk: u8 = (len as u8) & 0b11;
        for (i, &ch) in s.iter().enumerate() {
            let base = BitBase::try_from(ch)?;
            chunk |= base.twobit() << (2 + i * 2);
        }
        Ok(ByteChunk(chunk))
    }
}

impl TryFrom<String> for ByteChunk {
    type Error = Error;

    /// Convert a String of length 1 to 3 into a ByteChunk.
    ///
    /// Returns an error if the input is empty, longer than 3, or contains invalid bases.
    fn try_from(s: String) -> Result<Self, Self::Error> {
        let len = Self::check_len(&s)?;
        let chunk = Self::create_chunk(s.as_bytes(), len)?;
        Ok(ByteChunk(chunk))
    }
}

impl TryFrom<&[BitBase]> for ByteChunk {
    type Error = Error;

    /// Convert a slice of BitBase of length 1 to 3 into a ByteChunk.
    ///
    /// Returns an error if the input is empty or longer than 3.
    fn try_from(s: &[BitBase]) -> Result<Self, Self::Error> {
        let len = Self::check_len(s)?;
        let mut chunk: u8 = (len as u8) & 0b11;
        for (i, &base) in s.iter().enumerate() {
            chunk |= base.twobit() << (2 + i * 2);
        }
        Ok(ByteChunk(chunk))
    }
}

impl From<u8> for ByteChunk {
    /// Create a ByteChunk directly from its packed u8 representation.
    ///
    /// The lower two bits indicate the length (1 to 3), and the remaining bits store the bases.
    fn from(b: u8) -> Self {
        ByteChunk(b)
    }
}

impl From<&[u8; 1]> for ByteChunk {
    /// Convert a byte array of length 1 into a ByteChunk.
    ///
    /// This always succeeds and creates a chunk with length 1.
    fn from(s: &[u8; 1]) -> Self {
        let chunk = Self::create_chunk(s, 1).unwrap(); // cannot fail
        ByteChunk(chunk)
    }
}

impl From<&[u8; 2]> for ByteChunk {
    /// Convert a byte array of length 2 into a ByteChunk.
    ///
    /// This always succeeds and creates a chunk with length 2.
    fn from(s: &[u8; 2]) -> Self {
        let chunk = Self::create_chunk(s, 2).unwrap(); // cannot fail
        ByteChunk(chunk)
    }
}

impl From<&[u8; 3]> for ByteChunk {
    /// Convert a byte array of length 3 into a ByteChunk.
    ///
    /// This always succeeds and creates a chunk with length 3.
    fn from(s: &[u8; 3]) -> Self {
        let chunk = Self::create_chunk(s, 3).unwrap(); // cannot fail
        ByteChunk(chunk)
    }
}

impl From<ByteChunk> for String {
    /// Convert a ByteChunk back into a String of length 1 to 3.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::ByteChunk;
    /// let c = ByteChunk::try_from("AC").unwrap();
    /// let s: String = c.into();
    /// assert_eq!(s, "AC");
    /// ```
    fn from(c: ByteChunk) -> Self {
        c.as_array().iter().filter_map(|&b| b.map(char::from)).collect()
    }
}

impl From<ByteChunk> for Vec<char> {
    /// Convert a ByteChunk back into a Vec<char> of length 1 to 3.
    fn from(c: ByteChunk) -> Self {
        c.as_array().iter().filter_map(|&b| b.map(char::from)).collect()
    }
}

impl From<ByteChunk> for Vec<u8> {
    /// Convert a ByteChunk back into a Vec<u8> of ASCII bytes length 1 to 3.
    fn from(c: ByteChunk) -> Self {
        c.as_array().iter().filter_map(|&b| b.map(u8::from)).collect()
    }
}

impl From<ByteChunk> for Vec<usize> {
    /// Convert a ByteChunk back into a Vec<usize> of alphabet indices length 1 to 3.
    fn from(c: ByteChunk) -> Self {
        c.as_array().iter().filter_map(|&b| b.map(usize::from)).collect()
    }
}

impl From<ByteChunk> for Vec<BitBase> {
    /// Convert a ByteChunk back into a Vec<BitBase> of length 1 to 3.
    fn from(c: ByteChunk) -> Self {
        c.as_array().iter().filter_map(|&b| b).collect()
    }
}

impl From<ByteChunk> for u8 {
    /// Convert a ByteChunk into its packed u8 representation.
    fn from(c: ByteChunk) -> Self {
        c.0
    }
}

/// Iterator over the bases stored in a `ByteChunk`.
///
/// Yields `BitBase` values in order from the first to the last base.
pub struct ByteChunkIntoIter {
    chunk: ByteChunk,
    index: usize,
}

impl Iterator for ByteChunkIntoIter {
    type Item = BitBase;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.chunk.len() {
            let some_base = self.chunk.get(self.index);
            self.index += 1;
            some_base
        } else {
            None
        } 
    }
}

impl IntoIterator for ByteChunk {
    type Item = BitBase;
    type IntoIter = ByteChunkIntoIter;

    /// Create an iterator over the bases in this ByteChunk.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use centrevo::types::{ByteChunk, BitBase};
    /// let c = ByteChunk::try_from("ACG").unwrap();
    /// let v: Vec<BitBase> = c.into_iter().collect();
    /// assert_eq!(v, vec![BitBase::A, BitBase::C, BitBase::G]);
    /// ```
    fn into_iter(self) -> Self::IntoIter {
        ByteChunkIntoIter {
            chunk: self,
            index: 0,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    // ----------------------
    // Tests grouped by method under test
    // Each test function is named: byte_chunk_<method>_<case>
    // ----------------------

    // Tests for ByteChunk::try_from conversions
    #[test]
    fn byte_chunk_try_from_str_normal() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.len(), 3);
    }

    #[test]
    fn byte_chunk_try_from_bytes_normal() {
        let c = ByteChunk::try_from(&b"AC"[..]).unwrap();
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn byte_chunk_try_from_chars_normal() {
        let chars = ['A', 'C', 'G'];
        let c = ByteChunk::try_from(&chars[..]).unwrap();
        assert_eq!(c.len(), 3);
    }

    #[test]
    fn byte_chunk_try_from_string_normal() {
        let s = String::from("A");
        let c = ByteChunk::try_from(s).unwrap();
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn byte_chunk_try_from_bitbase_slice_normal() {
        let bb = [BitBase::A, BitBase::C, BitBase::G];
        let c = ByteChunk::try_from(&bb[..]).unwrap();
        assert_eq!(c.len(), 3);
    }

    // Tests for length/accessor methods: len, is_empty
    #[test]
    fn byte_chunk_len_single_case() {
        assert_eq!(ByteChunk::try_from("A").unwrap().len(), 1);
    }

    #[test]
    fn byte_chunk_len_two_case() {
        assert_eq!(ByteChunk::try_from("AC").unwrap().len(), 2);
    }

    #[test]
    fn byte_chunk_len_three_case() {
        assert_eq!(ByteChunk::try_from("ACG").unwrap().len(), 3);
    }

    #[test]
    fn byte_chunk_is_empty_edge() {
        // empty packed representation (0) is allowed as a raw u8 -> ByteChunk
        let empty = ByteChunk::from(0u8);
        assert!(empty.is_empty());
    }

    // Tests for get / first / second / third / as_array
    #[test]
    fn byte_chunk_get_index0_returns_a() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.get(0).unwrap(), BitBase::A);
    }

    #[test]
    fn byte_chunk_get_index1_returns_c() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.get(1).unwrap(), BitBase::C);
    }

    #[test]
    fn byte_chunk_get_index2_returns_g() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.get(2).unwrap(), BitBase::G);
    }

    #[test]
    fn byte_chunk_get_out_of_range() {
        let c = ByteChunk::try_from("AC").unwrap();
        assert!(c.get(2).is_none());
        assert!(c.get(99).is_none());
    }

    #[test]
    fn byte_chunk_as_array() {
        let c = ByteChunk::try_from("AC").unwrap();
        let arr = c.as_array();
        assert_eq!(arr, [Some(BitBase::A), Some(BitBase::C), None]);
    }

    #[test]
    fn byte_chunk_first_returns_a() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.first(), Some(BitBase::A));
    }

    #[test]
    fn byte_chunk_second_returns_c() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.second(), Some(BitBase::C));
    }

    #[test]
    fn byte_chunk_third_returns_g() {
        let c = ByteChunk::try_from("ACG").unwrap();
        assert_eq!(c.third(), Some(BitBase::G));
    }

    // Tests for conversion-to (Into) implementations
    #[test]
    fn byte_chunk_into_string_acg() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let s: String = c.into();
        assert_eq!(s, "ACG");
    }

    #[test]
    fn byte_chunk_into_vecchar_acg() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let vchar: Vec<char> = c.into();
        assert_eq!(vchar, vec!['A', 'C', 'G']);
    }

    #[test]
    fn byte_chunk_into_vecu8_acg() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let vbyte: Vec<u8> = c.into();
        assert_eq!(vbyte, vec![b'A', b'C', b'G']);
    }

    #[test]
    fn byte_chunk_into_vecbitbase_acg() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let vbb: Vec<BitBase> = c.into();
        assert_eq!(vbb, vec![BitBase::A, BitBase::C, BitBase::G]);
    }

    #[test]
    fn byte_chunk_into_u8_packed() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let packed: u8 = c.into();
        assert_eq!(packed, 0b10_01_00_11);
    }

    // Tests for IntoIterator (iterator)
    #[test]
    fn byte_chunk_into_iter() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let v: Vec<BitBase> = c.into_iter().collect();
        assert_eq!(v, vec![BitBase::A, BitBase::C, BitBase::G]);
    }

    // Tests for error / edge-case behavior of TryFrom
    #[test]
    fn byte_chunk_try_from_empty_failure() {
        assert!(ByteChunk::try_from("").is_err());
    }

    #[test]
    fn byte_chunk_try_from_too_long_failure() {
        assert!(ByteChunk::try_from("ACGT").is_err());
    }

    #[test]
    fn byte_chunk_try_from_invalid_base_failure() {
        assert!(ByteChunk::try_from("X").is_err());
    }

    #[test]
    fn byte_chunk_try_from_bytes_rejects_numeric_packed_values() {
        // &[u8] must be ASCII base bytes; numeric packed values are invalid
        assert!(ByteChunk::try_from(&[0u8][..]).is_err());
        assert!(ByteChunk::try_from(&[1u8, 2u8][..]).is_err());
        assert!(ByteChunk::try_from(&[3u8, 0u8, 1u8][..]).is_err());
    }

    // Tests focused on From<u8> and roundtrips
    #[test]
    fn byte_chunk_from_u8_empty_and_single() {
        // empty
        let empty = ByteChunk::from(0u8);
        assert!(empty.is_empty());
        let s: String = empty.into();
        assert_eq!(s, "");

        // single-base packed: length=1 (0b01), base A (0b00) at bits 2..3 -> 0b00000001
        let single_packed = 0b00_00_00_01u8; // equivalently 1
        let single = ByteChunk::from(single_packed);
        assert_eq!(single.len(), 1);
        assert_eq!(single.first(), Some(BitBase::A));
    }

    #[test]
    fn byte_chunk_into_vecs_empty() {
        let empty = ByteChunk::from(0u8);
        let vchars: Vec<char> = empty.into();
        assert!(vchars.is_empty());
        let vbytes: Vec<u8> = ByteChunk::from(0u8).into();
        assert!(vbytes.is_empty());
        let vbb: Vec<BitBase> = ByteChunk::from(0u8).into();
        assert!(vbb.is_empty());
    }

    #[test]
    fn byte_chunk_from_into_roundtrip_u8() {
        let original = ByteChunk::try_from("T").unwrap();
        let packed: u8 = original.into();
        let recreated = ByteChunk::from(packed);
        // roundtrip: same len and base
        assert_eq!(recreated.len(), 1);
        assert_eq!(recreated.first(), Some(BitBase::T));
        // and converting back to u8 yields same packed value
        let packed2: u8 = recreated.into();
        assert_eq!(packed2, packed);
    }

    // Tests for Into<Vec<BitBase>> conversions at various lengths
    #[test]
    fn byte_chunk_into_vecbitbase_one() {
        let one = ByteChunk::try_from("A").unwrap();
        let v1: Vec<BitBase> = one.into();
        assert_eq!(v1, vec![BitBase::A]);
    }

    #[test]
    fn byte_chunk_into_vecbitbase_two() {
        let two = ByteChunk::try_from("AC").unwrap();
        let v2: Vec<BitBase> = two.into();
        assert_eq!(v2, vec![BitBase::A, BitBase::C]);
    }

    #[test]
    fn byte_chunk_into_vecbitbase_three() {
        let three = ByteChunk::try_from("ACG").unwrap();
        let v3: Vec<BitBase> = three.into();
        assert_eq!(v3, vec![BitBase::A, BitBase::C, BitBase::G]);
    }

    #[test]
    fn byte_chunk_from_array_refs() {
        let a1: ByteChunk = ByteChunk::from(&[b'A'; 1]);
        assert_eq!(a1.len(), 1);
        let a2: ByteChunk = ByteChunk::from(&[b'A', b'C']);
        assert_eq!(a2.len(), 2);
        let a3: ByteChunk = ByteChunk::from(&[b'A', b'C', b'G']);
        assert_eq!(a3.len(), 3);
    }

    #[test]
    fn byte_chunk_try_from_usize_indices() {
        // &[usize] interprets values as alphabet indices 0..=3
        let u1 = [0usize];
        let c1 = ByteChunk::try_from(&u1[..]).unwrap();
        assert_eq!(c1.first(), Some(BitBase::A));

        let u2 = [0usize, 1usize];
        let c2 = ByteChunk::try_from(&u2[..]).unwrap();
        assert_eq!(c2.as_array(), [Some(BitBase::A), Some(BitBase::C), None]);

        let u3 = [0usize, 1usize, 2usize];
        let c3 = ByteChunk::try_from(&u3[..]).unwrap();
        assert_eq!(c3.as_array(), [Some(BitBase::A), Some(BitBase::C), Some(BitBase::G)]);
    }

    // Tests for Deref and DerefMut behavior
    #[test]
    fn byte_chunk_raw_and_mut() {
        let mut c = ByteChunk::try_from("A").unwrap();
        // Deref to u8 to inspect packed representation
        let packed: u8 = *c.raw();
        assert!(packed & 0b11 == 1);
        // mutate the inner byte via DerefMut
        *c.raw_mut() = 0u8; // now empty representation
        assert!(c.is_empty());
    }

    // More get bounds checks
    #[test]
    fn byte_chunk_get_out_of_bounds_none() {
        let c = ByteChunk::try_from("A").unwrap();
        assert!(c.get(1).is_none());
        assert!(c.get(999).is_none());
    }

    #[test]
    fn byte_chunk_iterator_order() {
        let c = ByteChunk::try_from("ACG").unwrap();
        let v: Vec<BitBase> = c.into_iter().collect();
        assert_eq!(v, vec![BitBase::A, BitBase::C, BitBase::G]);
    }

    #[test]
    fn byte_chunk_roundtrip_string_and_packed() {
        let original = ByteChunk::try_from("T").unwrap();
        let s: String = original.into();
        assert_eq!(s, "T");
        let packed: u8 = ByteChunk::try_from("T").unwrap().into();
        let recreated = ByteChunk::from(packed);
        assert_eq!(recreated.first(), Some(BitBase::T));
    }

    #[test]
    fn byte_chunk_check_len_ok() {
        // call check_len directly with a valid length (3) to exercise the Ok(len) return
        let arr = [b'A', b'C', b'G'];
        let len = ByteChunk::check_len(&arr);
        assert!(len.is_ok());
        let len = len.unwrap();
        assert_eq!(len, 3);
    }

    #[test]
    fn byte_chunk_check_len_success_via_try_from_bytes() {
        // call TryFrom<&[u8]> with a valid length (1) to exercise check_len OK path
        let bytes: &[u8] = &b"A"[..];
        let c = ByteChunk::try_from(bytes).unwrap();
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn byte_chunk_check_len_direct_vec() {
        // call check_len directly with a Vec<u8> to exercise the Ok(len) return
        let v = vec![b'A'];
        let len = ByteChunk::check_len(&v).unwrap();
        assert_eq!(len, 1);
    }
}
