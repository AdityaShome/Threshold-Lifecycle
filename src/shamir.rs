use crate::error::{Error, Result};
use crate::field::FieldElement;
use crate::party::{Epoch, PartyId, Policy};

#[derive(Clone, Debug)]
pub struct Share {
    pub party: PartyId,
    pub value: FieldElement,
    pub epoch: Epoch,
}

pub fn share(_secret: FieldElement, _policy: &Policy, _epoch: Epoch) -> Result<Vec<Share>> {
    Err(Error::NotImplemented("shamir::share"))
}

pub fn reconstruct(_shares: &[Share], _policy: &Policy) -> Result<FieldElement> {
    Err(Error::NotImplemented("shamir::reconstruct"))
}
