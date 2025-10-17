use crate::Error;
use crate::traits::ByteCharacter;


/// A compact representation of a nucleotide base.
///
/// The enum discriminants are the packed 2-bit values (A=0, C=1, G=2, T=3).
/// Use `TryFrom<char>` or `TryFrom<u8>` to parse from textual or packed forms.
///
/// # Examples
///
/// ```rust d
/// use centrevo::types::BitBase;
/// assert_eq!(BitBase::try_from('A').unwrap(), BitBase::A);
/// assert_eq!(BitBase::try_from(b'g').unwrap(), BitBase::G);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BitBase {
    /// Adenine as a packed 2-bit value 0
    A = 0b00,
    /// Cytosine as a packed 2-bit value 1
    C = 0b01,
    /// Guanine as a packed 2-bit value 2
    G = 0b10,
    /// Thymine as a packed 2-bit value 3
    T = 0b11,
}

impl BitBase {
    /// Return the packed 2-bit value for this base (0..=3).
    #[inline(always)]
    pub fn twobit(self) -> u8 {
        self as u8
    }

    /// Convert a packed 2-bit value (0..=3) into a BitBase.
    ///
    /// This is a fast, infallible conversion for internal use.
    /// The function does not check for values outside 0..=3, as the mask ensures only the lower two bits are used.
    #[inline(always)]
    pub fn from_2bit(bits: u8) -> Self {
        match bits & 0b11 {
            0 => BitBase::A,
            1 => BitBase::C,
            2 => BitBase::G,
            3 => BitBase::T,
            // Only 0..=3 are possible, so no other cases can occur.
            _ => unreachable!("Invalid 2-bit byte representation"),
        }
    }

    /// Convert a packed 2-bit value (0..=3) into the corresponding ASCII byte.
    /// 
    /// This is a fast, infallible conversion for internal use when the
    /// caller already knows the value fits in 0..=3.
    #[inline(always)]
    pub fn twobit_to_ascii_byte(bits: u8) -> u8 {
        match bits & 0b11 {
            0 => b'A',
            1 => b'C',
            2 => b'G',
            3 => b'T',
            // Only 0..=3 are possible, so no other cases can occur.
            _ => unreachable!(),
        }
    }
}

impl ByteCharacter for BitBase {
    /// Convert the character to its 2-bit byte representation.
    fn to_raw_byte(&self) -> u8 {
        self.twobit()
    }

    /// Convert the character to its ASCII byte representation.
    fn to_ascii_byte(&self) -> u8 {
        u8::from(*self)
    }

    /// Convert a 2-bit byte representation into a BitBase.
    fn from_raw_byte(byte: u8) -> Self {
        Self::from_2bit(byte)
    }

    /// Convert an ASCII byte into a BitBase.
    fn from_ascii_byte(byte: u8) -> Self {
        // Use TryFrom<u8> implementation to handle conversion and errors.
        BitBase::try_from(byte).expect("Invalid ASCII character for BitBase")
    }
}

impl TryFrom<char> for BitBase {
    type Error = Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'A' | 'a' => Ok(BitBase::A),
            'C' | 'c' => Ok(BitBase::C),
            'G' | 'g' => Ok(BitBase::G),
            'T' | 't' => Ok(BitBase::T),
            _ => Err(Error::InvalidBase(c)),
        }
    }
}

impl TryFrom<u8> for BitBase {
    type Error = Error;

    fn try_from(b: u8) -> Result<Self, Self::Error> {
        // Assume input is ASCII byte code for a letter
        match b {
            b'A' | b'a' => Ok(BitBase::A),
            b'C' | b'c' => Ok(BitBase::C),
            b'G' | b'g' => Ok(BitBase::G),
            b'T' | b't' => Ok(BitBase::T),
            _ => Err(Error::InvalidBaseByte(b)),
        }
    }
}

impl TryFrom<usize> for BitBase {
    type Error = Error;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(BitBase::A),
            1 => Ok(BitBase::C),
            2 => Ok(BitBase::G),
            3 => Ok(BitBase::T),
            _ => Err(Error::InvalidBaseUsize(value)),
        }
    }
}

impl From<BitBase> for u8 {
    fn from(b: BitBase) -> Self {
        match b {
            BitBase::A => b'A',
            BitBase::C => b'C',
            BitBase::G => b'G',
            BitBase::T => b'T',
        }
    }
}

impl From<BitBase> for char  {
    fn from(b: BitBase) -> Self {
        match b {
            BitBase::A => 'A',
            BitBase::C => 'C',
            BitBase::G => 'G',
            BitBase::T => 'T',
        }
    }
}

impl From<BitBase> for usize {
    fn from(b: BitBase) -> Self {
        match b {
            BitBase::A => 0,
            BitBase::C => 1,
            BitBase::G => 2,
            BitBase::T => 3,
        }
    }
}

impl AsRef<u8> for BitBase {
    fn as_ref(&self) -> &u8 {
        match self {
            BitBase::A => &b'A',
            BitBase::C => &b'C',
            BitBase::G => &b'G',
            BitBase::T => &b'T',
        }
    }
}

impl AsRef<char> for BitBase {
    fn as_ref(&self) -> &char {
        match self {
            BitBase::A => &'A',
            BitBase::C => &'C',
            BitBase::G => &'G',
            BitBase::T => &'T',
        }
    }
}

impl AsRef<usize> for BitBase {
    fn as_ref(&self) -> &usize {
        match self {
            BitBase::A => &0,
            BitBase::C => &1,
            BitBase::G => &2,
            BitBase::T => &3,
        }
    }
}

// Default to A which is 0 in packed form.
impl Default for BitBase {
    fn default() -> Self {
        BitBase::A
    }
}


/// A byte-based representation of a nucleotide base.
/// 
/// This newtype wraps a `u8` where the byte is expected to be one of the ASCII
/// codes for 'A', 'C', 'G', or 'T'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteBase(u8);

impl ByteBase {
    /// Create a new ByteBase from an ASCII byte.
    pub fn new(byte: u8) -> Result<Self, Error> {
        match byte {
            b'A' | b'a' | b'C' | b'c' | b'G' | b'g' | b'T' | b't' => Ok(ByteBase(byte)),
            _ => Err(Error::InvalidBaseByte(byte)),
        }
    }

    /// Get the ASCII byte representation of the ByteBase.
    pub fn as_ascii_byte(&self) -> u8 {
        self.0
    }
}

impl ByteCharacter for ByteBase {
    /// Returns the ASCII byte representation.
    fn to_raw_byte(&self) -> u8 {
        self.0
    }

    /// Convert the character to its ASCII byte representation.
    fn to_ascii_byte(&self) -> u8 {
        self.0
    }

    /// Convert a 2-bit byte representation into a ByteBase.
    fn from_raw_byte(byte: u8) -> Self {
        ByteBase::new(byte).expect("Invalid ASCII character for ByteBase")
    }

    /// Convert an ASCII byte into a ByteBase.
    fn from_ascii_byte(byte: u8) -> Self {
        ByteBase::new(byte).expect("Invalid ASCII character for ByteBase")
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitbase_try_from_chars() {
        // letters (case-insensitive)
        assert_eq!(BitBase::try_from('A').unwrap(), BitBase::A);
        assert_eq!(BitBase::try_from('c').unwrap(), BitBase::C);
        assert_eq!(BitBase::try_from('G').unwrap(), BitBase::G);
        assert_eq!(BitBase::try_from('t').unwrap(), BitBase::T);
    }

    #[test]
    fn bitbase_try_from_ascii_codes() {
        // ASCII byte codes for letters
        assert_eq!(BitBase::try_from(b'A').unwrap(), BitBase::A);
        assert_eq!(BitBase::try_from(b'g').unwrap(), BitBase::G);
    }

    #[test]
    fn bitbase_from_packed_bits() {
        // packed 2-bit values must use the explicit API
        assert_eq!(BitBase::from_2bit(0u8), BitBase::A);
        assert_eq!(BitBase::from_2bit(1u8), BitBase::C);
        assert_eq!(BitBase::from_2bit(2u8), BitBase::G);
        assert_eq!(BitBase::from_2bit(3u8), BitBase::T);
    }

    #[test]
    fn bitbase_try_from_invalid_inputs() {
        // invalid letter and out-of-range/非-ASCII base byte
        assert!(BitBase::try_from('X').is_err());
        assert!(BitBase::try_from(255u8).is_err());
        // numeric packed values are NOT valid ASCII input for TryFrom<u8>
        assert!(BitBase::try_from(0u8).is_err());
        assert!(BitBase::try_from(1u8).is_err());
        assert!(BitBase::try_from(2u8).is_err());
        assert!(BitBase::try_from(3u8).is_err());
    }

    #[test]
    fn bitbase_to_u8() {
        assert_eq!(u8::from(BitBase::A), b'A');
        assert_eq!(u8::from(BitBase::C), b'C');
        assert_eq!(u8::from(BitBase::G), b'G');
        assert_eq!(u8::from(BitBase::T), b'T');
    }

    #[test]
    fn bitbase_to_char() {
        assert_eq!(char::from(BitBase::A), 'A');
        assert_eq!(char::from(BitBase::C), 'C');
        assert_eq!(char::from(BitBase::G), 'G');
        assert_eq!(char::from(BitBase::T), 'T');
    }

    #[test]
    fn bitbase_bits() {
        assert_eq!(BitBase::A.twobit(), 0u8);
        assert_eq!(BitBase::C.twobit(), 1u8);
        assert_eq!(BitBase::G.twobit(), 2u8);
        assert_eq!(BitBase::T.twobit(), 3u8);
    }
}
