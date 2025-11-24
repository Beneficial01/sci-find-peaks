use sci_find_peaks::{find_peaks, FindPeaksOptions, PeakProperties};
use serde::Deserialize;
use std::fs::File;
use std::io::BufReader;
use approx::{assert_abs_diff_eq, abs_diff_eq};
use std::path::Path;

// ============================================================================
//   PART 1: Synthetic Edge Cases (Unit Logic Verification)
//   Matches output from `generate_data.py` (test_data.json)
// ============================================================================

#[derive(Deserialize, Debug)]
struct SyntheticTestCase {
    name: String,
    input_data: Vec<f64>,
    expected_peaks: Vec<usize>,
    expected_properties: PeakProperties,
}

fn get_options_for_synthetic_case(name: &str) -> FindPeaksOptions {
    let mut opts = FindPeaksOptions::default();
    match name {
        "simple" => {},
        "height" => {
            opts.height = Some((Some(5.0), None));
        },
        "prominence" => {
            opts.prominence = Some((Some(1.0), None));
        },
        "width" => {
            opts.width = Some((Some(2.0), None));
            opts.prominence = Some((Some(0.5), None));
            opts.rel_height = 0.75;
        },
        "distance" => {
            opts.distance = Some(20);
        },
        "threshold" => {
            opts.threshold = Some((Some(0.1), None));
        },
        "plateau" => {
             opts.plateau_size = Some((Some(2), None));
        },
        "wlen_test" => {
            opts.prominence = Some((Some(1.0), None));
            opts.wlen = Some(10);
        },
        _ => panic!("Unknown synthetic test case: {}", name),
    }
    opts
}

#[test]
fn test_synthetic_scipy_edge_cases() {
    // Looks for test_data.json in the project root
    let path = Path::new("test_data.json");
    if !path.exists() {
        println!("SKIPPING: 'test_data.json' not found. Run 'python generate_data.py' to enable edge case tests.");
        return;
    }

    let file = File::open(path).expect("Failed to open test_data.json");
    let reader = BufReader::new(file);
    let suite: Vec<SyntheticTestCase> = serde_json::from_reader(reader).expect("JSON parse error");

    for case in suite {
        // println!("Testing Synthetic Case: {}", case.name);
        
        let opts = get_options_for_synthetic_case(&case.name);
        let result = find_peaks(&case.input_data, &opts).expect("Rust execution failed");
        
        // 1. Check Peaks
        assert_eq!(result.peaks, case.expected_peaks, "Peaks mismatch in {}", case.name);
        
        // 2. Check Properties
        let props = result.properties;
        let exp = case.expected_properties;
        
        if let Some(p) = props.prominences {
            let e = exp.prominences.as_ref().expect("Expected prominences missing");
            for (a, b) in p.iter().zip(e.iter()) {
                assert_abs_diff_eq!(a, b, epsilon = 1e-6);
            }
        }
        
        if let Some(w) = props.widths {
            let e = exp.widths.as_ref().expect("Expected widths missing");
             for (a, b) in w.iter().zip(e.iter()) {
                assert_abs_diff_eq!(a, b, epsilon = 1e-6);
            }
        }

        if let Some(lb) = props.left_bases {
             assert_eq!(lb, exp.left_bases.unwrap(), "Left bases mismatch");
        }
        
        if case.name == "plateau" {
             assert_eq!(props.plateau_sizes.unwrap(), exp.plateau_sizes.unwrap(), "Plateau sizes mismatch");
        }
    }
}

// ============================================================================
//   PART 2: Real World Benchmark (Production Data Verification)
//   Matches output from `generate_benchmark_data.py` (data/peak_test_data.json)
// ============================================================================

#[derive(Deserialize, Debug)]
struct BenchmarkData {
    filename: String,
    profiles: Vec<BenchmarkProfile>,
}

#[derive(Deserialize, Debug)]
struct BenchmarkProfile {
    col_index: usize,
    x_um: f64,
    filtered: Vec<f64>,
    peaks: BenchmarkExpectedPeaks,
}

#[derive(Deserialize, Debug)]
struct BenchmarkExpectedPeaks {
    indices: Vec<usize>,
    prominences: Vec<f64>,
    widths: Vec<f64>,
    width_heights: Vec<f64>,
    left_bases: Vec<usize>,
    right_bases: Vec<usize>,
}

#[test]
fn test_real_world_vk6_data() {
    let path = Path::new("data/peak_test_data.json");
    if !path.exists() {
        println!("SKIPPING: 'data/peak_test_data.json' not found. Run benchmark generation script to enable.");
        return;
    }
    
    let file = File::open(path).expect("Failed to open benchmark data file");
    let reader = BufReader::new(file);
    
    println!("Parsing benchmark JSON...");
    let data: BenchmarkData = serde_json::from_reader(reader).expect("Failed to parse benchmark JSON");
    let profile_count = data.profiles.len();
    println!("Loaded {} profiles from {}", profile_count, data.filename);

    // Identical options to FlaringAnalyzer.py
    let options = FindPeaksOptions {
        prominence: Some((Some(0.0), None)), 
        width: Some((Some(0.0), None)),
        ..FindPeaksOptions::default()
    };

    let mut total_peaks_checked = 0;

    for profile in data.profiles {
        let input_signal = &profile.filtered;
        
        let result = find_peaks(input_signal, &options);
        
        match result {
            Ok(found) => {
                // A. Check Peak Indices
                assert_eq!(
                    found.peaks, 
                    profile.peaks.indices, 
                    "Peak mismatch at Col Index {} (X={}um)", 
                    profile.col_index, profile.x_um
                );

                let count = found.peaks.len();
                total_peaks_checked += count;
                
                if count == 0 { continue; }

                let props = found.properties;

                // B. Check Prominences
                if let Some(calc_prom) = props.prominences {
                    let exp_prom = profile.peaks.prominences;
                    for (i, (c, e)) in calc_prom.iter().zip(exp_prom.iter()).enumerate() {
                        assert!(abs_diff_eq!(c, e, epsilon = 1e-5), 
                            "Prominence mismatch at Col {}, PeakIdx {}: left={}, right={}", profile.col_index, i, c, e);
                    }
                }

                // C. Check Widths
                if let Some(calc_widths) = props.widths {
                    let exp_widths = profile.peaks.widths;
                    for (i, (c, e)) in calc_widths.iter().zip(exp_widths.iter()).enumerate() {
                        assert!(abs_diff_eq!(c, e, epsilon = 1e-5), 
                            "Width mismatch at Col {}, PeakIdx {}: left={}, right={}", profile.col_index, i, c, e);
                    }
                }

                // D. Check Width Heights
                if let Some(calc_wh) = props.width_heights {
                    let exp_wh = profile.peaks.width_heights;
                    for (i, (c, e)) in calc_wh.iter().zip(exp_wh.iter()).enumerate() {
                        assert!(abs_diff_eq!(c, e, epsilon = 1e-5),
                            "Width Height mismatch at Col {}, PeakIdx {}: left={}, right={}", profile.col_index, i, c, e);
                    }
                }

                // E. Check Bases
                if let Some(calc_lb) = props.left_bases {
                    assert_eq!(calc_lb, profile.peaks.left_bases, 
                        "Left Bases mismatch at Col {}", profile.col_index);
                }
                if let Some(calc_rb) = props.right_bases {
                    assert_eq!(calc_rb, profile.peaks.right_bases, 
                        "Right Bases mismatch at Col {}", profile.col_index);
                }
            },
            Err(e) => {
                panic!("Rust execution failed at Col Index {}: {:?}", profile.col_index, e);
            }
        }
    }
    
    println!("Success! Verified {} peaks across {} profiles.", total_peaks_checked, profile_count);
}