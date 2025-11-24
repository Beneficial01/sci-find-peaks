use sci_find_peaks::{find_peaks, FindPeaksOptions};
use plotters::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Generate synthetic data
    let x: Vec<f64> = (0..1000).map(|i| i as f64 * 0.1).collect();
    let y: Vec<f64> = x.iter().map(|&t| {
        let background = (t * 0.1).sin() * 5.0;
        let peak1 = (-((t - 20.0).powi(2)) / 2.0).exp() * 10.0;
        let peak2 = (-((t - 50.0).powi(2)) / 0.5).exp() * 8.0;
        let noise = (t * 50.0).sin() * 0.1; // Deterministic noise
        background + peak1 + peak2 + noise
    }).collect();

    // 2. Configure FindPeaks
    let options = FindPeaksOptions {
        height: Some((Some(1.0), None)), // Lowered from 5.0 to catch the peak in the sine valley
        prominence: Some((Some(1.0), None)),
        width: Some((Some(1.0), None)),  // Lowered from 2.0 to catch the narrow middle peak
        ..FindPeaksOptions::default()
    };

    // 3. Run find_peaks
    let result = find_peaks(&y, &options)?;
    
    println!("Found {} peaks", result.peaks.len());
    for (i, &peak_idx) in result.peaks.iter().enumerate() {
        println!("Peak {}: Index={}, Height={:.2}", i, peak_idx, y[peak_idx]);
    }

    // 4. Visualize with Plotters
    let root = BitMapBackend::new("peaks_plot.png", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption("Sci-Find-Peaks Example", ("sans-serif", 50).into_font())
        .margin(10)
        .x_label_area_size(30)
        .y_label_area_size(30)
        .build_cartesian_2d(0f64..100f64, -10f64..20f64)?;

    chart.configure_mesh().draw()?;

    // Draw Signal
    chart.draw_series(LineSeries::new(
        x.iter().zip(y.iter()).map(|(&x, &y)| (x, y)),
        &BLUE,
    ))?
    .label("Signal")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));

    // Draw Peaks
    chart.draw_series(PointSeries::of_element(
        result.peaks.iter().map(|&idx| (x[idx], y[idx])),
        5,
        &RED,
        &|coord, size, style| {
            EmptyElement::at(coord) + Circle::new((0, 0), size, style.filled())
        },
    ))?
    .label("Peaks")
    .legend(|(x, y)| Circle::new((x + 10, y), 5, RED.filled()));

    // Draw Properties (Widths)
    if let Some(widths) = result.properties.widths {
        let left_ips = result.properties.left_ips.unwrap();
        let right_ips = result.properties.right_ips.unwrap();
        let width_heights = result.properties.width_heights.unwrap();

        for i in 0..widths.len() {
            let l_x = left_ips[i] * 0.1; // Convert index to x domain
            let r_x = right_ips[i] * 0.1;
            let h = width_heights[i];
            
            chart.draw_series(LineSeries::new(
                vec![(l_x, h), (r_x, h)],
                &GREEN,
            ))?;
        }
    }

    chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    println!("Plot saved to peaks_plot.png");

    Ok(())
}
