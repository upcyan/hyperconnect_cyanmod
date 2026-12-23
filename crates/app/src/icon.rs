//! Original Cyanmod vector mark: ocean matrix, cyan bidirectional signals, and a central pulse.
//! The raster is generated directly from shapes so it stays crisp at 32, 64, and 256 pixels.

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let len2 = abx * abx + aby * aby;
    let t = if len2 > 0.0 {
        (((px - ax) * abx + (py - ay) * aby) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = ax + abx * t;
    let cy = ay + aby * t;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

/// Renders the Cyanmod mark at any square RGBA size (straight alpha).
pub fn build_brand_rgba(size: u32) -> (Vec<u8>, u32, u32) {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let scale = 128.0 / size.max(1) as f32;
    let half = 58.0_f32;
    let corner = 28.0_f32;
    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) * scale;
            let py = (y as f32 + 0.5) * scale;
            let qx = (px - 64.0).abs() - (half - corner);
            let qy = (py - 64.0).abs() - (half - corner);
            let sd =
                (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - corner;
            let coverage = (0.75 / scale - sd).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            // Vertical ocean gradient: ink at the crown fading into saturated teal below.
            let t = ((py - 6.0) / 116.0).clamp(0.0, 1.0);
            let mut rgb = [
                8.0 + (7.0 - 8.0) * t,
                35.0 + (158.0 - 35.0) * t,
                45.0 + (182.0 - 45.0) * t,
            ];
            // Glass-like inner rim follows the rounded contour.
            let rim = (-sd - 1.2).abs();
            let rim_a = (1.6 - rim).clamp(0.0, 1.0) * 0.26;
            let cyan = [30.0, 200.0, 218.0];
            for (channel, value) in rgb.iter_mut().enumerate() {
                *value += (cyan[channel] - *value) * rim_a;
            }
            // Upper and lower directional arrows plus rounded caps.
            let up = dist_to_segment(px, py, 41.0, 46.0, 90.0, 46.0).min(
                dist_to_segment(px, py, 90.0, 46.0, 80.0, 35.0)
                    .min(dist_to_segment(px, py, 90.0, 46.0, 80.0, 57.0)),
            );
            let down = dist_to_segment(px, py, 87.0, 82.0, 38.0, 82.0).min(
                dist_to_segment(px, py, 38.0, 82.0, 48.0, 71.0)
                    .min(dist_to_segment(px, py, 38.0, 82.0, 48.0, 93.0)),
            );
            let arrow_a = (4.5 - up.min(down)).clamp(0.0, 1.0);
            let signal = [94.0, 234.0, 245.0];
            for (channel, value) in rgb.iter_mut().enumerate() {
                *value += (signal[channel] - *value) * arrow_a;
            }
            // Central white-cyan pulse sets the mark apart from upstream's blue emblem.
            let pulse = ((px - 64.0).powi(2) + (py - 64.5).powi(2)).sqrt();
            let pulse_a = (7.5 - pulse).clamp(0.0, 1.0);
            let white = [238.0, 250.0, 252.0];
            for (channel, value) in rgb.iter_mut().enumerate() {
                *value += (white[channel] - *value) * pulse_a;
            }
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = rgb[0].round().clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = rgb[1].round().clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = rgb[2].round().clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = (coverage * 255.0).round() as u8;
        }
    }
    (rgba, size, size)
}
