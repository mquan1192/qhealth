//! One picture out of many frames, each with its second in the corner.

/// Size of a frame on the sheet: six across make about 1000 px.
pub const CELL_W: usize = 166;
pub const CELL_H: usize = 94;
/// Frames are read at twice the size: the sharpness of a small picture says
/// little, and halving it smooths the result.
pub const FRAME_W: usize = CELL_W * 2;
pub const FRAME_H: usize = CELL_H * 2;
pub const FRAME_BYTES: usize = FRAME_W * FRAME_H * 3;
const COLUMNS: usize = 6;

/// A frame of [`FRAME_BYTES`] (RGB) and its second in the video.
#[derive(Clone)]
pub struct Frame {
    pub second: f64,
    pub rgb: Vec<u8>,
}

/// Keeps the sharpest frame of each of `count` equal stretches of time.
pub struct Picker {
    from: f64,
    length: f64,
    best: Vec<Option<(f64, Frame)>>,
}

impl Picker {
    pub fn new(from: f64, to: f64, count: usize) -> Self {
        Self {
            from,
            length: (to - from).max(0.001),
            best: vec![None; count],
        }
    }

    pub fn add(&mut self, second: f64, rgb: &[u8]) {
        let n = self.best.len();
        let at = ((second - self.from) / self.length * n as f64).max(0.0) as usize;
        let slot = &mut self.best[at.min(n - 1)];
        let score = sharpness(rgb);
        if slot.as_ref().is_none_or(|(s, _)| score > *s) {
            *slot = Some((
                score,
                Frame {
                    second,
                    rgb: rgb.to_vec(),
                },
            ));
        }
    }

    pub fn frames(self) -> Vec<Frame> {
        self.best.into_iter().flatten().map(|(_, f)| f).collect()
    }
}

/// Variance of the Laplacian of the green channel: low for a blurred, moving
/// or empty picture.
fn sharpness(rgb: &[u8]) -> f64 {
    let at = |x: usize, y: usize| f64::from(rgb[(y * FRAME_W + x) * 3 + 1]);
    let (mut sum, mut squares, mut n) = (0.0, 0.0, 0.0);
    for y in 1..FRAME_H - 1 {
        for x in 1..FRAME_W - 1 {
            let v = at(x - 1, y) + at(x + 1, y) + at(x, y - 1) + at(x, y + 1) - 4.0 * at(x, y);
            sum += v;
            squares += v * v;
            n += 1.0;
        }
    }
    squares / n - (sum / n) * (sum / n)
}

/// The sheet: width, height, RGB.
pub fn compose(frames: &[Frame]) -> (usize, usize, Vec<u8>) {
    let columns = COLUMNS.min(frames.len().max(1));
    let (w, h) = (
        columns * CELL_W,
        frames.len().div_ceil(columns).max(1) * CELL_H,
    );
    let mut out = vec![0; w * h * 3];
    for (i, f) in frames.iter().enumerate() {
        let (left, top) = (i % columns * CELL_W, i / columns * CELL_H);
        for y in 0..CELL_H {
            for x in 0..CELL_W {
                for c in 0..3 {
                    let px =
                        |dx, dy| u32::from(f.rgb[((y * 2 + dy) * FRAME_W + x * 2 + dx) * 3 + c]);
                    let v = (px(0, 0) + px(1, 0) + px(0, 1) + px(1, 1)) / 4;
                    out[((top + y) * w + left + x) * 3 + c] = v as u8;
                }
            }
        }
        label(&mut out, w, left, top, &text_of(f.second));
    }
    (w, h, out)
}

/// Whole seconds, or one decimal.
fn text_of(second: f64) -> String {
    let tenths = (second * 10.0).round() / 10.0;
    format!("{tenths}")
}

/// Digits and the point, 5 × 7, a byte a row.
const FONT: [[u8; 7]; 11] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
    [0, 0, 0, 0, 0, 12, 12],
];

/// White on a black box, twice the size of the font.
fn label(out: &mut [u8], w: usize, left: usize, top: usize, text: &str) {
    const ZOOM: usize = 2;
    let wide = (text.len() * 6 + 1) * ZOOM;
    for y in 0..9 * ZOOM {
        for x in 0..wide.min(CELL_W) {
            let (col, row) = (x / ZOOM, y / ZOOM);
            let lit = col > 0 && row > 0 && row < 8 && {
                let glyph = match text.as_bytes()[((col - 1) / 6).min(text.len() - 1)] {
                    d @ b'0'..=b'9' => usize::from(d - b'0'),
                    _ => 10,
                };
                let bit = (col - 1) % 6;
                bit < 5 && FONT[glyph][row - 1] >> (4 - bit) & 1 == 1
            };
            let at = ((top + y) * w + left + x) * 3;
            out[at..at + 3].fill(if lit { 255 } else { 0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(v: u8) -> Vec<u8> {
        vec![v; FRAME_BYTES]
    }

    fn striped() -> Vec<u8> {
        (0..FRAME_BYTES)
            .map(|i| if i / 3 % 4 < 2 { 0 } else { 255 })
            .collect()
    }

    #[test]
    fn the_sharpest_of_each_stretch() {
        let mut p = Picker::new(0.0, 20.0, 2);
        p.add(1.0, &flat(9));
        p.add(3.0, &striped());
        p.add(5.0, &flat(9));
        p.add(20.0, &flat(9));
        let got: Vec<f64> = p.frames().iter().map(|f| f.second).collect();
        assert_eq!(got, [3.0, 20.0]);
    }

    #[test]
    fn sheet_size() {
        let f = Frame {
            second: 436.0,
            rgb: flat(100),
        };
        let (w, h, px) = compose(&vec![f.clone(); 42]);
        assert_eq!((w, h, px.len()), (996, 658, 996 * 658 * 3));
        assert_eq!(compose(&[f]).0, CELL_W);
        assert_eq!(text_of(436.0), "436");
        assert_eq!(text_of(61.5333), "61.5");
    }
}
