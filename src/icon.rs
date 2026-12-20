const SIZE: u32 = 22;
pub const HISTORY_LEN: usize = 12;

const PADDING: f32 = 2.0;
const HALF_THICKNESS: f32 = 0.9;
const DOT_RADIUS: f32 = 1.4;
const FILL_STRENGTH: f32 = 0.25;

const GREEN: [u8; 3] = [52, 199, 89];
const AMBER: [u8; 3] = [255, 159, 10];
const RED: [u8; 3] = [255, 69, 58];

pub fn icon_rgba(history: &[f32]) -> (Vec<u8>, u32, u32) {
    let pixel_count = (SIZE * SIZE) as usize;
    let mut pixels = vec![0u8; pixel_count * 4];

    if history.is_empty() {
        return (pixels, SIZE, SIZE);
    }

    let values: Vec<f32> = history
        .iter()
        .map(|&v| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
        .collect();

    let last = *values.last().unwrap_or(&0.0);
    let [r, g, b] = if last < 0.6 {
        GREEN
    } else if last <= 0.85 {
        AMBER
    } else {
        RED
    };

    let w = SIZE as f32;
    let h = SIZE as f32;
    let x_min = PADDING;
    let x_max = w - 1.0 - PADDING;
    let y_min = PADDING;
    let y_max = h - 1.0 - PADDING;
    let n = values.len();

    let points: Vec<(f32, f32)> = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = if n > 1 {
                x_min + (i as f32 / (n - 1) as f32) * (x_max - x_min)
            } else {
                (w - 1.0) / 2.0
            };
            let y = y_min + (1.0 - v) * (y_max - y_min);
            (x, y)
        })
        .collect();

    let last_point = *points.last().unwrap();

    for py in 0..SIZE {
        let y = py as f32 + 0.5;
        for px in 0..SIZE {
            let x = px as f32 + 0.5;
            let mut coverage: f32 = 0.0;

            if n > 1 {
                let mut dist = f32::INFINITY;
                for seg in points.windows(2) {
                    let d = distance_to_segment(x, y, seg[0], seg[1]);
                    if d < dist {
                        dist = d;
                    }
                }
                coverage = (HALF_THICKNESS + 0.5 - dist).clamp(0.0, 1.0);

                if x >= x_min && x <= x_max {
                    let curve_y = polyline_y(&points, x);
                    let below = (y - curve_y + 0.5).clamp(0.0, 1.0);
                    coverage = coverage.max(below * FILL_STRENGTH);
                }
            }

            let dot_dist = ((x - last_point.0).powi(2) + (y - last_point.1).powi(2)).sqrt();
            let dot_coverage = (DOT_RADIUS + 0.5 - dot_dist).clamp(0.0, 1.0);
            coverage = coverage.max(dot_coverage);

            let alpha = (coverage * 255.0).round() as u8;
            let i = ((py * SIZE + px) * 4) as usize;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = alpha;
        }
    }

    (pixels, SIZE, SIZE)
}

fn distance_to_segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len_sq = dx * dx + dy * dy;
    let t = if len_sq > 0.0 {
        (((x - a.0) * dx + (y - a.1) * dy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let proj_x = a.0 + t * dx;
    let proj_y = a.1 + t * dy;
    ((x - proj_x).powi(2) + (y - proj_y).powi(2)).sqrt()
}

fn polyline_y(points: &[(f32, f32)], x: f32) -> f32 {
    for seg in points.windows(2) {
        let (x0, y0) = seg[0];
        let (x1, y1) = seg[1];
        if x >= x0 && x <= x1 && x1 > x0 {
            let t = (x - x0) / (x1 - x0);
            return y0 + t * (y1 - y0);
        }
    }
    points.last().map(|p| p.1).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * SIZE + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    fn opaque(rgba: &[u8], x: u32, y: u32) -> bool {
        pixel(rgba, x, y)[3] >= 200
    }

    fn row_has_opaque(rgba: &[u8], y: u32) -> bool {
        (0..SIZE).any(|x| opaque(rgba, x, y))
    }

    fn row_is_transparent(rgba: &[u8], y: u32) -> bool {
        (0..SIZE).all(|x| pixel(rgba, x, y)[3] == 0)
    }

    fn opaque_colors(rgba: &[u8]) -> Vec<[u8; 3]> {
        (0..SIZE * SIZE)
            .filter_map(|i| {
                let idx = (i * 4) as usize;
                let a = rgba[idx + 3];
                (a == 255).then(|| [rgba[idx], rgba[idx + 1], rgba[idx + 2]])
            })
            .collect()
    }

    #[test]
    fn dimensions_and_buffer_size() {
        let (rgba, width, height) = icon_rgba(&[0.5; HISTORY_LEN]);
        assert_eq!(width, 22);
        assert_eq!(height, 22);
        assert_eq!(rgba.len(), 22 * 22 * 4);
        assert_eq!(HISTORY_LEN, 12);
    }

    #[test]
    fn empty_history_is_fully_transparent() {
        let (rgba, width, height) = icon_rgba(&[]);
        assert_eq!(width, 22);
        assert_eq!(height, 22);
        assert_eq!(rgba.len(), 22 * 22 * 4);
        assert!(rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 0));
    }

    #[test]
    fn zeros_draw_near_bottom_and_leave_top_transparent() {
        let (rgba, _, _) = icon_rgba(&[0.0; HISTORY_LEN]);
        assert!(row_has_opaque(&rgba, 18));
        assert!(row_has_opaque(&rgba, 19));
        for y in 0..15 {
            assert!(row_is_transparent(&rgba, y), "row {y} should be empty");
        }
    }

    #[test]
    fn ones_draw_near_top() {
        let (rgba, _, _) = icon_rgba(&[1.0; HISTORY_LEN]);
        assert!(row_has_opaque(&rgba, 1));
        assert!(row_has_opaque(&rgba, 2));
        for y in 12..SIZE {
            assert!(!row_has_opaque(&rgba, y), "row {y} should not be solid");
        }
    }

    #[test]
    fn non_finite_and_out_of_range_values_are_clamped() {
        let (nan, _, _) = icon_rgba(&[f32::NAN; HISTORY_LEN]);
        let (zeros, _, _) = icon_rgba(&[0.0; HISTORY_LEN]);
        assert_eq!(nan, zeros);

        let (high, _, _) = icon_rgba(&[5.0; HISTORY_LEN]);
        let (ones, _, _) = icon_rgba(&[1.0; HISTORY_LEN]);
        assert_eq!(high, ones);

        let (low, _, _) = icon_rgba(&[-1.0; HISTORY_LEN]);
        assert_eq!(low, zeros);
    }

    #[test]
    fn line_color_follows_last_value() {
        let (green, _, _) = icon_rgba(&[0.2; HISTORY_LEN]);
        let colors = opaque_colors(&green);
        assert!(!colors.is_empty());
        assert!(colors.iter().all(|&c| c == GREEN));

        let (amber, _, _) = icon_rgba(&[0.7; HISTORY_LEN]);
        let colors = opaque_colors(&amber);
        assert!(!colors.is_empty());
        assert!(colors.iter().all(|&c| c == AMBER));

        let (red, _, _) = icon_rgba(&[0.95; HISTORY_LEN]);
        let colors = opaque_colors(&red);
        assert!(!colors.is_empty());
        assert!(colors.iter().all(|&c| c == RED));

        // Threshold boundaries: amber includes 0.6 and 0.85, red starts above 0.85.
        let (at_60, _, _) = icon_rgba(&[0.6; HISTORY_LEN]);
        assert!(opaque_colors(&at_60).iter().all(|&c| c == AMBER));
        let (at_85, _, _) = icon_rgba(&[0.85; HISTORY_LEN]);
        assert!(opaque_colors(&at_85).iter().all(|&c| c == AMBER));
    }

    #[test]
    fn color_is_taken_from_the_most_recent_value() {
        let mut history = [0.2; HISTORY_LEN];
        history[HISTORY_LEN - 1] = 0.95;
        let (rgba, _, _) = icon_rgba(&history);
        assert!(opaque_colors(&rgba).iter().all(|&c| c == RED));
    }

    #[test]
    fn different_histories_produce_different_icons() {
        let (zeros, _, _) = icon_rgba(&[0.0; HISTORY_LEN]);
        let (ones, _, _) = icon_rgba(&[1.0; HISTORY_LEN]);
        let rising: Vec<f32> = (0..HISTORY_LEN)
            .map(|i| i as f32 / (HISTORY_LEN - 1) as f32)
            .collect();
        let (rise, _, _) = icon_rgba(&rising);

        assert_ne!(zeros, ones);
        assert_ne!(zeros, rise);
        assert_ne!(ones, rise);
    }

    #[test]
    fn single_point_history_draws_accent_only() {
        let (rgba, width, height) = icon_rgba(&[0.5]);
        assert_eq!(width, 22);
        assert_eq!(height, 22);
        assert!(!opaque_colors(&rgba).is_empty());
    }
}
