use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Failed to parse task from input: {0}")]
    ParseError(String),
}

pub type Result<T> = std::result::Result<T, Error>;
