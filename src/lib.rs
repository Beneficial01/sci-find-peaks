pub mod error;
pub mod types;
pub mod find_peaks;

pub use error::FindPeaksError;
pub use types::{FindPeaksOptions, PeakData, PeakProperties};
pub use find_peaks::find_peaks;