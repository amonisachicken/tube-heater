// 2D spot prototype: ambient (unlit) + userlevel (lit) blended by a moving radial mask.
pub static USERLEVEL: &[u8] = include_bytes!("../../../gui/app/assets/spot2d/userlevel.rgba");
pub static AMBIENT: &[u8] = include_bytes!("../../../gui/app/assets/spot2d/ambient.rgba");

pub const WIDTH: u32 = 1024;
pub const HEIGHT: u32 = 640;

pub fn compose(cx: f32, cy: f32) -> Vec<u8> {
    let w = WIDTH as usize;
    let h = HEIGHT as usize;
    // The whole area outside the spot is static ambient. Start from that copy and only
    // touch the 260x260 box that can contain the 130 px spot.
    let mut out = AMBIENT.to_vec();
    let inner = 100.0f32;
    let outer = 130.0f32;
    let inv = 1.0 / (outer - inner);
    let warm_ratio = [1.2474f32, 0.9596, 0.6717];
    let x0 = (cx - outer).floor().clamp(0.0, w as f32) as usize;
    let y0 = (cy - outer).floor().clamp(0.0, h as f32) as usize;
    let x1 = (cx + outer).ceil().clamp(0.0, w as f32) as usize;
    let y1 = (cy + outer).ceil().clamp(0.0, h as f32) as usize;

    for y in y0..y1 {
        let dy = y as f32 + 0.5 - cy;
        for x in x0..x1 {
            let dx = x as f32 + 0.5 - cx;
            let r = (dx * dx + dy * dy).sqrt();
            if r >= outer {
                continue;
            }
            let t = ((r - inner) * inv).clamp(0.0, 1.0);
            let t = t * t * (3.0 - 2.0 * t);
            let m = 1.0 - t;
            let u = ((r - inner) * inv).clamp(0.0, 1.0);

            // Warm the penumbra without raising its luminance. The edge stays darker than
            // the core, but becomes more saturated amber, matching the 256-frame renders.
            let ramp = (u / 0.55).clamp(0.0, 1.0);
            let ramp = ramp * ramp * (3.0 - 2.0 * ramp);
            let fade = 1.0 - ((u - 0.9) / 0.1).clamp(0.0, 1.0);
            let fade = fade * fade * (3.0 - 2.0 * fade);
            let tint = ramp * fade;

            let i = (y * w + x) * 4;
            let mut blended = [0.0f32; 3];
            for c in 0..3 {
                let amb = AMBIENT[i + c] as f32;
                let lit = USERLEVEL[i + c] as f32;
                blended[c] = amb * (1.0 - m) + lit * m;
            }
            let lum = blended[0] * 0.2126 + blended[1] * 0.7152 + blended[2] * 0.0722;
            for c in 0..3 {
                let warmed = lum * warm_ratio[c];
                out[i + c] = (blended[c] * (1.0 - tint) + warmed * tint)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}
