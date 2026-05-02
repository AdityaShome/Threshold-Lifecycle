use crate::error::{Error, Result};
use crate::party::{Epoch, Policy};
use crate::shamir::Share;

pub fn reshare(
    _old_shares: &[Share],
    _old_policy: &Policy,
    _new_policy: &Policy,
    _next_epoch: Epoch,
) -> Result<Vec<Share>> {
    Err(Error::NotImplemented("reshare::reshare"))
}
