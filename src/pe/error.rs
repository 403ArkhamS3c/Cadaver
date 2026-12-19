//! Error types for the PE parser.
//!
//! Every parse failure is represented as a [`ParseError`]. The parser never
//! panics on malformed input: all bounds and arithmetic checks return an error
//! instead.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ParseError {
    #[error("file too small: {size} bytes, need at least {needed} bytes")]
    Truncated { needed: usize, size: usize },

    #[error("invalid DOS magic: expected {expected:?}, got {got:?}")]
    BadDosMagic { expected: [u8; 2], got: [u8; 2] },

    #[error("invalid PE signature: expected {expected:?}, got {got:?}")]
    BadPeSignature { expected: [u8; 4], got: [u8; 4] },

    #[error("e_lfanew points outside the file: {offset:#x} (file size {size:#x})")]
    LfanewOutOfBounds { offset: u32, size: usize },

    #[error("unsupported optional header magic: {magic:#x}")]
    BadOptionalMagic { magic: u16 },

    #[error("section {index} header out of bounds (offset {offset:#x})")]
    SectionHeaderOutOfBounds { index: usize, offset: usize },

    #[error("section {index} name is not valid UTF-8/ASCII")]
    BadSectionName { index: usize },

    #[error("fixed-size field {field} contains invalid ASCII")]
    NonAsciiField { field: &'static str },

    #[error("RVA {rva:#x} is not mapped by any section")]
    RvaUnmapped { rva: u32 },

    #[error("range overflow: offset {offset:#x} + size {size:#x} exceeds address space")]
    RangeOverflow { offset: usize, size: usize },

    #[error("range out of bounds: offset {offset:#x} + size {size:#x} > buffer length {len:#x}")]
    RangeOutOfBounds { offset: usize, size: usize, len: usize },

    #[error("invalid value for {field}: {value:#x}")]
    InvalidValue { field: &'static str, value: u64 },

    #[error("section count {count} is implausible (max {max})")]
    ImplausibleSectionCount { count: u16, max: u16 },
}
