use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldElement {
    value: i64,
    modulus: i64,
}

impl FieldElement {
    pub fn new(value: i64, modulus: i64) -> Result<Self> {
        if modulus <= 1 {
            return Err(Error::InvalidInput("modulus must be > 1"));
        }
        let mut v = value % modulus;
        if v < 0 {
            v += modulus;
        }
        Ok(Self { value: v, modulus })
    }

    pub fn value(self) -> i64 {
        self.value
    }

    pub fn modulus(self) -> i64 {
        self.modulus
    }
}
