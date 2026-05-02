use crate::error::{Error, Result};
use crate::party::{Epoch, Policy};
use crate::shamir::Share;

pub fn refresh(_shares: &[Share], _policy: &Policy, _next_epoch: Epoch) -> Result<Vec<Share>> {
    Err(Error::NotImplemented("refresh::refresh"))
}
