use crate::error::{Error, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PartyId(u32);

impl PartyId {
    pub fn new(id: u32) -> Result<Self> {
        if id == 0 {
            return Err(Error::InvalidInput("party id must be non-zero"));
        }
        Ok(Self(id))
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Epoch(pub u64);

#[derive(Clone, Debug)]
pub struct Policy {
    pub threshold: u32,
    pub participants: Vec<PartyId>,
}

impl Policy {
    pub fn validate(&self) -> Result<()> {
        if self.threshold == 0 {
            return Err(Error::InvalidInput("threshold must be > 0"));
        }
        if self.participants.is_empty() {
            return Err(Error::InvalidInput("participants cannot be empty"));
        }
        if self.threshold as usize > self.participants.len() {
            return Err(Error::InvalidInput("threshold exceeds participant count"));
        }
        Ok(())
    }
}
