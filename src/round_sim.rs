use crate::error::{Error, Result};
use crate::party::{Epoch, PartyId};

#[derive(Clone, Debug)]
pub enum RoundMessage {
    Placeholder { from: PartyId, to: PartyId, epoch: Epoch },
}

#[derive(Clone, Debug)]
pub struct RoundState {
    pub round: u32,
    pub epoch: Epoch,
}

impl RoundState {
    pub fn new(round: u32, epoch: Epoch) -> Result<Self> {
        if round == 0 {
            return Err(Error::InvalidInput("round must be > 0"));
        }
        Ok(Self { round, epoch })
    }
}
