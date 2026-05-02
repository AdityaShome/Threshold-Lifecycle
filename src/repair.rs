use crate::error::{Error, Result};
use crate::party::{Epoch, PartyId, Policy};
use crate::shamir::Share;

pub fn repair_share(
    _lost_party: PartyId,
    _helpers: &[Share],
    _policy: &Policy,
    _epoch: Epoch,
) -> Result<Share> {
    Err(Error::NotImplemented("repair::repair_share"))
}
