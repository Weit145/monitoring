pub fn icon_rgba(load: f32) -> (Vec<u8>, u32, u32) {
    let _ = load;
    const SIZE: u32 = 16;
    let pixels = vec![255u8; (SIZE * SIZE * 4) as usize];
    (pixels, SIZE, SIZE)
}
