#[derive(Debug)]
pub enum Error {
    InvalidInput(&'static str),
    NotImplemented(&'static str),
}

pub type Result<T> = std::result::Result<T, Error>;
