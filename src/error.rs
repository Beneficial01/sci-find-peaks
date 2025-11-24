use thiserror::Error;

#[derive(Error, Debug)]
pub enum FindPeaksError {
    #[error("Input data cannot be empty")]
    EmptyInput,

    #[error("Distance must be >= 1, got {0}")]
    InvalidDistance(usize),

    #[error("Window length (wlen) must be > 1, got {0}")]
    InvalidWindowLength(usize),

    #[error("Relative height must be >= 0.0, got {0}")]
    InvalidRelHeight(f64),
    
    #[error("Data contains NaN values, which are not supported")]
    NaNValuesDetected,
}