const SIZE: u32 = 22;

const GREEN: [u8; 3] = [76, 175, 80];
const AMBER: [u8; 3] = [255, 193, 7];
const RED: [u8; 3] = [244, 67, 54];

pub fn icon_rgba(load: f32) -> (Vec<u8>, u32, u32) {
    let load = if load.is_finite() {
        load.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let [r, g, b] = if load < 0.6 {
        GREEN
    } else if load <= 0.85 {
        AMBER
    } else {
        RED
    };

    let size = SIZE as f32;
    let center = size / 2.0;
    let radius = size / 2.0 - 1.0;

    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let coverage = (radius + 0.5 - dist).clamp(0.0, 1.0);
            let alpha = (coverage * 255.0).round() as u8;
            pixels.extend_from_slice(&[r, g, b, alpha]);
        }
    }

    (pixels, SIZE, SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * SIZE + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn dimensions_and_buffer_size() {
        let (rgba, width, height) = icon_rgba(0.0);
        assert_eq!(width, 22);
        assert_eq!(height, 22);
        assert_eq!(rgba.len(), 22 * 22 * 4);
    }

    #[test]
    fn circle_is_filled_and_transparent_at_corners() {
        let (rgba, _, _) = icon_rgba(0.0);
        assert_eq!(pixel(&rgba, 11, 11)[3], 255);
        assert_eq!(pixel(&rgba, 0, 0)[3], 0);
        assert_eq!(pixel(&rgba, 21, 21)[3], 0);
    }

    #[test]
    fn color_thresholds() {
        let (green, _, _) = icon_rgba(0.0);
        assert_eq!(pixel(&green, 11, 11), [76, 175, 80, 255]);

        let (amber, _, _) = icon_rgba(0.6);
        assert_eq!(pixel(&amber, 11, 11), [255, 193, 7, 255]);

        let (amber_upper, _, _) = icon_rgba(0.85);
        assert_eq!(pixel(&amber_upper, 11, 11), [255, 193, 7, 255]);

        let (red, _, _) = icon_rgba(0.9);
        assert_eq!(pixel(&red, 11, 11), [244, 67, 54, 255]);
    }

    #[test]
    fn out_of_range_and_non_finite_load() {
        let (high, _, _) = icon_rgba(5.0);
        assert_eq!(pixel(&high, 11, 11), [244, 67, 54, 255]);

        let (low, _, _) = icon_rgba(-1.0);
        assert_eq!(pixel(&low, 11, 11), [76, 175, 80, 255]);

        let (nan, _, _) = icon_rgba(f32::NAN);
        assert_eq!(pixel(&nan, 11, 11), [76, 175, 80, 255]);
    }
}
