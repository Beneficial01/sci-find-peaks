use serde::{Deserialize, Serialize};

/// Configuration for the find_peaks function.
/// Implements the Builder pattern.
#[derive(Debug, Clone)]
pub struct FindPeaksOptions {
    /// Required height of peaks.
    pub height: Option<(Option<f64>, Option<f64>)>, // (min, max)
    
    /// Required threshold (vertical distance to its direct neighbors).
    pub threshold: Option<(Option<f64>, Option<f64>)>, // (min, max)
    
    /// Required minimal horizontal distance (>= 1) in samples between neighbouring peaks.
    pub distance: Option<usize>,
    
    /// Required prominence of peaks.
    pub prominence: Option<(Option<f64>, Option<f64>)>, // (min, max)
    
    /// Required width of peaks in samples.
    pub width: Option<(Option<f64>, Option<f64>)>, // (min, max)
    
    /// Used for calculation of prominence, if None, it searches the whole signal.
    pub wlen: Option<usize>,
    
    /// Used for calculation of width, relative to prominence. Default 0.5.
    pub rel_height: f64,
    
    /// Required size of the flat top of peaks in samples.
    pub plateau_size: Option<(Option<usize>, Option<usize>)>, // (min, max)
}

impl Default for FindPeaksOptions {
    fn default() -> Self {
        Self {
            height: None,
            threshold: None,
            distance: None,
            prominence: None,
            width: None,
            wlen: None,
            rel_height: 0.5,
            plateau_size: None,
        }
    }
}

/// The result structure containing peaks and their calculated properties.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PeakData {
    /// Indices of the peaks in the input data
    pub peaks: Vec<usize>,
    
    /// Properties map (mimicking the dictionary returned by SciPy)
    pub properties: PeakProperties,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PeakProperties {
    pub peak_heights: Option<Vec<f64>>,
    pub left_thresholds: Option<Vec<f64>>,
    pub right_thresholds: Option<Vec<f64>>,
    pub prominences: Option<Vec<f64>>,
    pub left_bases: Option<Vec<usize>>,
    pub right_bases: Option<Vec<usize>>,
    pub widths: Option<Vec<f64>>,
    pub width_heights: Option<Vec<f64>>,
    pub left_ips: Option<Vec<f64>>,
    pub right_ips: Option<Vec<f64>>,
    pub plateau_sizes: Option<Vec<usize>>,
    pub left_edges: Option<Vec<usize>>,
    pub right_edges: Option<Vec<usize>>,
}