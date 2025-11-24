use crate::error::FindPeaksError;
use crate::types::{FindPeaksOptions, PeakData, PeakProperties};

pub fn find_peaks(x: &[f64], options: &FindPeaksOptions) -> Result<PeakData, FindPeaksError> {
    if x.is_empty() {
        return Ok(PeakData { peaks: vec![], properties: PeakProperties::default() });
    }

    // 1. Find Local Maxima
    let (mut peaks, left_edges, right_edges) = find_local_maxima(x)?;
    
    let mut props = PeakProperties::default();

    // 2. Filter by Plateau Size
    if let Some((p_min, p_max)) = options.plateau_size {
        let sizes: Vec<usize> = right_edges.iter().zip(&left_edges)
            .map(|(r, l)| r - l + 1)
            .collect();
        
        let keep = filter_by_bounds_usize(&sizes, p_min, p_max);
        filter_arrays(&keep, &mut peaks);
        // Note: SciPy returns plateau properties if requested, even if filtered. 
        // For simplicity here, we only keep properties for the surviving peaks.
        props.plateau_sizes = Some(subset(&sizes, &keep));
        props.left_edges = Some(subset(&left_edges, &keep));
        props.right_edges = Some(subset(&right_edges, &keep));
    }

    // 3. Filter by Height
    if let Some((h_min, h_max)) = options.height {
        let heights: Vec<f64> = peaks.iter().map(|&i| x[i]).collect();
        let keep = filter_by_bounds_f64(&heights, h_min, h_max);
        filter_all_props(&keep, &mut peaks, &mut props);
        props.peak_heights = Some(subset(&heights, &keep));
    }

    // 4. Filter by Threshold
    if let Some((t_min, t_max)) = options.threshold {
        let (left_thresh, right_thresh) = calculate_thresholds(x, &peaks);
        // SciPy logic: min_threshold = min(left, right), max_threshold = max(left, right)
        // Checks: tmin <= min_thresh AND max_thresh <= tmax
        let mut keep = vec![true; peaks.len()];
        for i in 0..peaks.len() {
            let t1 = left_thresh[i];
            let t2 = right_thresh[i];
            let min_t = t1.min(t2);
            let max_t = t1.max(t2);
            
            if let Some(min_val) = t_min { if min_t < min_val { keep[i] = false; } }
            if let Some(max_val) = t_max { if max_t > max_val { keep[i] = false; } }
        }
        filter_all_props(&keep, &mut peaks, &mut props);
        props.left_thresholds = Some(subset(&left_thresh, &keep));
        props.right_thresholds = Some(subset(&right_thresh, &keep));
    }

    // 5. Filter by Distance
    if let Some(dist) = options.distance {
        if dist < 1 { return Err(FindPeaksError::InvalidDistance(dist)); }
        let keep = select_by_peak_distance(&peaks, x, dist);
        filter_all_props(&keep, &mut peaks, &mut props);
    }

    // 6. Calculate Prominence (needed for prominence filter OR width filter)
    let calc_prominence = options.prominence.is_some() || options.width.is_some();
    
    if calc_prominence {
        let (proms, l_bases, r_bases) = calculate_prominences(x, &peaks, options.wlen)?;
        props.prominences = Some(proms);
        props.left_bases = Some(l_bases);
        props.right_bases = Some(r_bases);
    }

    // 7. Filter by Prominence
    if let Some((p_min, p_max)) = options.prominence {
        if let Some(ref current_proms) = props.prominences {
            let keep = filter_by_bounds_f64(current_proms, p_min, p_max);
            filter_all_props(&keep, &mut peaks, &mut props);
        }
    }

    // 8. Calculate Widths
    if options.width.is_some() {
        let proms = props.prominences.as_ref().unwrap();
        let l_bases = props.left_bases.as_ref().unwrap();
        let r_bases = props.right_bases.as_ref().unwrap();
        
        let (widths, width_heights, left_ips, right_ips) = calculate_widths(
            x, &peaks, options.rel_height, proms, l_bases, r_bases
        )?;

        props.widths = Some(widths);
        props.width_heights = Some(width_heights);
        props.left_ips = Some(left_ips);
        props.right_ips = Some(right_ips);
    }

    // 9. Filter by Width
    if let Some((w_min, w_max)) = options.width {
         if let Some(ref current_widths) = props.widths {
            let keep = filter_by_bounds_f64(current_widths, w_min, w_max);
            filter_all_props(&keep, &mut peaks, &mut props);
        }
    }

    Ok(PeakData { peaks, properties: props })
}

// --- Algorithmic Helpers ---

fn find_local_maxima(x: &[f64]) -> Result<(Vec<usize>, Vec<usize>, Vec<usize>), FindPeaksError> {
    // Equivalent to _local_maxima_1d
    let mut peaks = Vec::new();
    let mut left_edges = Vec::new();
    let mut right_edges = Vec::new();
    
    let len = x.len();
    if len < 2 { return Ok((peaks, left_edges, right_edges)); }

    let mut i = 1;
    while i < len - 1 {
        // We need to look ahead to handle plateaus
        if x[i-1] < x[i] {
            let mut i_ahead = i + 1;
            
            // Find end of plateau
            while i_ahead < len && x[i_ahead] == x[i] {
                i_ahead += 1;
            }
            
            // i_ahead is now the first index *after* the flat top (or just i+1)
            // Check if it goes down
            if i_ahead < len && x[i_ahead] < x[i] {
                // Found a peak
                let left = i;
                let right = i_ahead - 1;
                let peak_idx = (left + right) / 2;
                
                peaks.push(peak_idx);
                left_edges.push(left);
                right_edges.push(right);
                
                // Skip the plateau
                i = i_ahead; 
                continue;
            }
        }
        i += 1;
    }
    
    Ok((peaks, left_edges, right_edges))
}

fn calculate_thresholds(x: &[f64], peaks: &[usize]) -> (Vec<f64>, Vec<f64>) {
    let mut left = Vec::with_capacity(peaks.len());
    let mut right = Vec::with_capacity(peaks.len());
    
    for &p in peaks {
        let h = x[p];
        let l_val = if p > 0 { x[p-1] } else { h }; // simplistic boundary handling, though peaks usually aren't at 0
        let r_val = if p < x.len() - 1 { x[p+1] } else { h };
        left.push(h - l_val);
        right.push(h - r_val);
    }
    (left, right)
}

fn select_by_peak_distance(peaks: &[usize], x: &[f64], distance: usize) -> Vec<bool> {
    // SciPy strategy:
    // 1. Sort peaks by height (descending).
    // 2. Iterate highest to lowest. Mark neighbors within distance as "removed".
    
    let n = peaks.len();
    let mut keep = vec![true; n];
    let mut priority: Vec<usize> = (0..n).collect();
    
    // Stable sort by height descending.
    priority.sort_by(|&a, &b| {
        let val_a = x[peaks[a]];
        let val_b = x[peaks[b]];
        val_b.partial_cmp(&val_a).unwrap_or(std::cmp::Ordering::Equal)
    });
    
    for i in 0..n {
        let idx_curr = priority[i];
        if !keep[idx_curr] { continue; }
        
        let loc_curr = peaks[idx_curr];
        
        for j in 0..n {
            if i == j { continue; } // same peak
            let idx_other = priority[j];
            
            if !keep[idx_other] { continue; } // Already removed by a bigger peak
            
            let loc_other = peaks[idx_other];
            let dist = if loc_curr > loc_other { loc_curr - loc_other } else { loc_other - loc_curr };
            
            if dist < distance {
                keep[idx_other] = false;
            }
        }
    }
    
    keep
}

fn calculate_prominences(x: &[f64], peaks: &[usize], wlen: Option<usize>) 
    -> Result<(Vec<f64>, Vec<usize>, Vec<usize>), FindPeaksError> 
{
    // Port of _peak_prominences logic
    let mut prominences = Vec::with_capacity(peaks.len());
    let mut left_bases = Vec::with_capacity(peaks.len());
    let mut right_bases = Vec::with_capacity(peaks.len());
    
    let x_len = x.len();

    for &peak in peaks {
        let peak_h = x[peak];
        
        // 1. Scan Left
        let mut i_min = 0;
        let mut i_max = x_len;
        
        if let Some(w) = wlen {
             if w > 1 {
                 i_min = peak.saturating_sub(w);
                 i_max = (peak + w).min(x_len);
             } else {
                 return Err(FindPeaksError::InvalidWindowLength(w));
             }
        }

        // Re-do scan with min tracking
        let mut curr_min = peak_h;
        let mut curr_base = peak;
        
        for i in (i_min..peak).rev() {
            if x[i] > peak_h {
                break;
            }
            if x[i] <= curr_min {
                curr_min = x[i];
                curr_base = i;
            }
        }
        let left_min = curr_min;
        let final_left_base = curr_base;

        // 2. Scan Right
        curr_min = peak_h;
        curr_base = peak;
        
        for i in (peak + 1)..i_max {
             if x[i] > peak_h {
                break;
            }
            if x[i] <= curr_min {
                curr_min = x[i];
                curr_base = i;
            }
        }
        let right_min = curr_min;
        let final_right_base = curr_base;

        // 3. Calculate Prominence
        let base_val = left_min.max(right_min);
        let prom = peak_h - base_val;
        
        prominences.push(prom);
        left_bases.push(final_left_base);
        right_bases.push(final_right_base);
    }
    
    Ok((prominences, left_bases, right_bases))
}

fn calculate_widths(
    x: &[f64], 
    peaks: &[usize], 
    rel_height: f64, 
    prominences: &[f64], 
    left_bases: &[usize], 
    right_bases: &[usize]
) -> Result<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>), FindPeaksError> {
    
    if rel_height < 0.0 { return Err(FindPeaksError::InvalidRelHeight(rel_height)); }

    let mut widths = Vec::with_capacity(peaks.len());
    let mut width_heights = Vec::with_capacity(peaks.len());
    let mut left_ips = Vec::with_capacity(peaks.len());
    let mut right_ips = Vec::with_capacity(peaks.len());

    for i in 0..peaks.len() {
        let p_idx = peaks[i];
        let prom = prominences[i];
        let h = x[p_idx];
        let evaluation_height = h - prom * rel_height;
        
        width_heights.push(evaluation_height);

        // Find intersection on Left
        // Range: [left_bases[i], p_idx]
        // We look for the zero crossing of (x - eval_height)
        let mut l_ip = p_idx as f64;
        let l_base = left_bases[i];
        
        // Scan backwards from peak
        for j in (l_base..p_idx).rev() {
            if x[j] < evaluation_height {
                // Crossing between j and j+1
                // Linear interp:
                // y0 = x[j], y1 = x[j+1] (which is >= eval_h)
                // x0 = j, x1 = j+1
                // slope = y1 - y0
                // fraction = (eval_h - y0) / slope
                // ip = j + fraction
                
                let y0 = x[j];
                let y1 = x[j+1];
                if y1 != y0 {
                    l_ip = j as f64 + (evaluation_height - y0) / (y1 - y0);
                } else {
                    l_ip = j as f64;
                }
                break;
            }
        }
        
        // Find intersection on Right
        // Range: [p_idx, right_bases[i]]
        let mut r_ip = p_idx as f64;
        let r_base = right_bases[i];
        
        for j in p_idx..r_base { // Scan forward
             if x[j+1] < evaluation_height {
                // Crossing between j and j+1
                // y0 = x[j] (>= eval), y1 = x[j+1] (< eval)
                
                let y0 = x[j];
                let y1 = x[j+1];
                if y0 != y1 {
                    // We want x where y=eval.
                    // slope = y1 - y0
                    // delta_y = eval - y0
                    // delta_x = delta_y / slope
                    r_ip = j as f64 + (evaluation_height - y0) / (y1 - y0);
                } else {
                    r_ip = j as f64;
                }
                break;
             }
        }
        
        widths.push(r_ip - l_ip);
        left_ips.push(l_ip);
        right_ips.push(r_ip);
    }
    
    Ok((widths, width_heights, left_ips, right_ips))
}


// --- Utility Helpers ---

fn filter_by_bounds_usize(data: &[usize], min: Option<usize>, max: Option<usize>) -> Vec<bool> {
    data.iter().map(|&v| {
        if let Some(m) = min { if v < m { return false; } }
        if let Some(m) = max { if v > m { return false; } }
        true
    }).collect()
}

fn filter_by_bounds_f64(data: &[f64], min: Option<f64>, max: Option<f64>) -> Vec<bool> {
    data.iter().map(|&v| {
        if let Some(m) = min { if v < m { return false; } }
        if let Some(m) = max { if v > m { return false; } }
        true
    }).collect()
}

fn subset<T: Clone>(data: &[T], keep: &[bool]) -> Vec<T> {
    data.iter()
        .zip(keep)
        .filter(|(_, k)| **k)
        .map(|(v, _)| v.clone())
        .collect()
}

fn filter_arrays(keep: &[bool], peaks: &mut Vec<usize>) {
    // Basic array filtering
    let mut new_peaks = Vec::new();
    for (i, &k) in keep.iter().enumerate() {
        if k { new_peaks.push(peaks[i]); }
    }
    *peaks = new_peaks;
}

fn filter_all_props(keep: &[bool], peaks: &mut Vec<usize>, props: &mut PeakProperties) {
    filter_arrays(keep, peaks);
    
    if let Some(ref v) = props.peak_heights { props.peak_heights = Some(subset(v, keep)); }
    if let Some(ref v) = props.left_thresholds { props.left_thresholds = Some(subset(v, keep)); }
    if let Some(ref v) = props.right_thresholds { props.right_thresholds = Some(subset(v, keep)); }
    if let Some(ref v) = props.prominences { props.prominences = Some(subset(v, keep)); }
    if let Some(ref v) = props.left_bases { props.left_bases = Some(subset(v, keep)); }
    if let Some(ref v) = props.right_bases { props.right_bases = Some(subset(v, keep)); }
    if let Some(ref v) = props.widths { props.widths = Some(subset(v, keep)); }
    if let Some(ref v) = props.width_heights { props.width_heights = Some(subset(v, keep)); }
    if let Some(ref v) = props.left_ips { props.left_ips = Some(subset(v, keep)); }
    if let Some(ref v) = props.right_ips { props.right_ips = Some(subset(v, keep)); }
    if let Some(ref v) = props.plateau_sizes { props.plateau_sizes = Some(subset(v, keep)); }
    if let Some(ref v) = props.left_edges { props.left_edges = Some(subset(v, keep)); }
    if let Some(ref v) = props.right_edges { props.right_edges = Some(subset(v, keep)); }
}