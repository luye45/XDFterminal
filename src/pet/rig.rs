//! The reader drawn from the reference SVG art, rasterized to color and layered with the icon's marks.

use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, Hsla, Pixels, Point, RenderImage, ScaledPixels, SharedString,
    TransformationMatrix, Window, point, px, radians, rgb, size,
};
use image::{Frame, RgbaImage};

use super::{
    WIDTH,
    look::{Mark, Pose},
};

const READER: &[u8] = include_bytes!("../../assets/pet/reader.svg");
/// The reader's box in the icon's units.
const VIEW: [f32; 4] = [110.0, 6.0, 292.0, 280.0];
const UNIT: f32 = WIDTH / VIEW[2];
/// Where the edge sits below the window top, in pixels.
const HEAD: f32 = 107.4;
/// The pixel size the SVG is rasterized at (2x the window width, for crispness).
const RASTER: u32 = 760;

/// A mark: its name, color, box, pivot, meaning, and shapes.
struct Part {
    name: &'static str,
    color: u32,
    frame: [f32; 4],
    pivot: (f32, f32),
    mark: Mark,
    shapes: &'static str,
}

#[rustfmt::skip]
const fn mark(name: &'static str, color: u32, frame: [f32; 4], pivot: (f32, f32), mark: Mark, shapes: &'static str) -> Part {
    Part { name, color, frame, pivot, mark, shapes }
}

/// Every mark, back to front.
#[rustfmt::skip]
const MARKS: &[Part] = &[
    mark("bang", 0xFFB020, [368.0, 35.0, 20.0, 75.0], (378.0, 107.0), Mark::Bang, r#"<path d="M371 38L385 38L380 86L376 86Z"/><circle cx="378" cy="100" r="7"/>"#),
    mark("bang-edge", 0x45233F, [368.0, 35.0, 20.0, 75.0], (378.0, 107.0), Mark::Bang, r#"<g fill="none" stroke="black" stroke-width="3"><path d="M371 38L385 38L380 86L376 86Z"/><circle cx="378" cy="100" r="7"/></g>"#),
    mark("z1", 0x9FA3D9, [348.0, 66.0, 28.0, 30.0], (362.0, 81.0), Mark::Z1, r#"<path fill="none" stroke="black" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" d="M352 70H372L352 92H372"/>"#),
    mark("z2", 0x9FA3D9, [376.0, 34.0, 22.0, 24.0], (387.0, 46.0), Mark::Z2, r#"<path fill="none" stroke="black" stroke-width="5" stroke-linecap="round" stroke-linejoin="round" d="M380 38H394L380 54H394"/>"#),
    mark("heart", 0xFF5C93, [349.0, 55.0, 58.0, 46.0], (378.0, 82.0), Mark::Heart, r#"<path d="M378 70C366 56 350 66 356 80C360 90 378 100 378 100C378 100 396 90 400 80C406 66 390 56 378 70Z"/>"#),
    mark("sparkle-l", 0xFFE48A, [123.0, 69.0, 34.0, 34.0], (140.0, 86.0), Mark::SparkleLeft, r#"<path d="M140 70Q143 84 156 86Q143 88 140 102Q137 88 124 86Q137 84 140 70Z"/>"#),
    mark("sparkle-r", 0xFFE48A, [367.0, 51.0, 26.0, 26.0], (380.0, 64.0), Mark::SparkleRight, r#"<path d="M380 52Q382 62 392 64Q382 66 380 76Q378 66 368 64Q378 62 380 52Z"/>"#),
    mark("drop", 0x9CD5FF, [336.0, 126.0, 22.0, 32.0], (346.0, 142.0), Mark::Drop, r#"<path d="M346 128Q356 144 350 152Q340 156 338 146Q338 138 346 128Z"/>"#),
    mark("drop-edge", 0x5AA0D8, [336.0, 126.0, 22.0, 32.0], (346.0, 142.0), Mark::Drop, r#"<path fill="none" stroke="black" stroke-width="2" d="M346 128Q356 144 350 152Q340 156 338 146Q338 138 346 128Z"/>"#),
];

/// The reader's rasterized art and every mark's key and SVG.
pub struct Rig {
    picture: Arc<RenderImage>,
    marks: Vec<(&'static Part, SharedString, Vec<u8>)>,
}

impl Rig {
    pub fn new() -> Self {
        let picture = Arc::new(rasterize_reader());
        let marks = (MARKS.iter())
            .map(|part| {
                let key = format!("reader/{}.svg", part.name).into();
                (part, key, svg(part).into_bytes())
            })
            .collect();
        Self { picture, marks }
    }

    /// Draws her in `pose`, her bottom on the edge at the head's box.
    pub fn paint(&self, origin: Point<Pixels>, pose: &Pose, window: &mut Window, cx: &App) {
        let scale = window.scale_factor();
        let (left, top) = (f32::from(origin.x), f32::from(origin.y));
        let at = |(x, y): (f32, f32)| {
            let x = (left + (x - VIEW[0]) * UNIT) * scale;
            (x, (top + (y - VIEW[1]) * UNIT) * scale)
        };
        let by = |(x, y): (f32, f32)| (x * UNIT * scale, y * UNIT * scale);
        let whole = shift(
            TransformationMatrix::unit(),
            by((pose.shake + pose.sway * 0.25 + pose.tilt * 0.35, -pose.lift)),
        );
        let breath = shift(whole, by((0.0, -pose.bob)));
        let head = turn(breath, at((256.0, 236.0)), pose.tilt);

        // The reader: full-color art, placed so her bottom sits on the edge.
        let drawn = self.picture.size(0);
        let height = WIDTH * drawn.height.0 as f32 / drawn.width.0 as f32;
        // The figure fills the head box; its bottom rides the edge, lifted by the pose.
        let placed = point(
            px(left + (pose.shake + pose.sway * 0.25 + pose.tilt * 0.35) * UNIT),
            px(top + HEAD - height - (pose.lift + pose.bob) * UNIT),
        );
        let bounds = Bounds::new(placed, size(px(WIDTH), px(height)));
        if let Err(error) = window.paint_image(
            bounds,
            bounds,
            Corners::default(),
            self.picture.clone(),
            0,
            false,
        ) {
            log::error!("pet: the reader does not draw: {error:#}");
        }

        for (part, key, svg) in &self.marks {
            let Some((_, motion)) = (pose.marks.iter()).find(|(mark, _)| *mark == part.mark) else {
                continue;
            };
            let pivot = at(part.pivot);
            let moved = shift(head, by(motion.at));
            let turned = turn(moved, pivot, motion.turn);
            let matrix = grow(turned, pivot, (motion.scale, motion.scale));
            let [x, y, w, h] = part.frame;
            let bounds = Bounds::new(
                origin + point(px((x - VIEW[0]) * UNIT), px((y - VIEW[1]) * UNIT)),
                size(px(w * UNIT), px(h * UNIT)),
            );
            let color = Hsla::from(rgb(part.color)).opacity(motion.alpha);
            let drawn =
                window.paint_svg(bounds, key.clone(), Some(svg.as_slice()), matrix, color, cx);
            if let Err(error) = drawn {
                log::error!("pet: the reader's {} does not draw: {error:#}", part.name);
            }
        }
    }
}

/// Rasterize the reference SVG into a full-color BGRA image for gpui.
fn rasterize_reader() -> RenderImage {
    // Scale the SVG's declared size up so usvg applies its viewBox transform at this resolution.
    let src = std::str::from_utf8(READER).expect("pet: reader.svg reads as UTF-8");
    let height = (RASTER as f32 * VIEW[3] / VIEW[2]).ceil() as u32;
    let sized = src.replacen(
        "width=\"292\" height=\"280\"",
        &format!("width=\"{}\" height=\"{}\"", RASTER, height),
        1,
    );
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(&sized, &options)
        .expect("pet: reader.svg parses");
    let size = tree.size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(
        size.width() as u32,
        size.height() as u32,
    )
    .expect("pet: reader pixmap allocates");
    // usvg already folded the viewBox into the root transform.
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let mut bytes = pixmap.data().to_vec();
    // gpui's RenderImage is straight BGRA; resvg emits sRGB RGBA.
    for pixel in bytes.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let rgba = RgbaImage::from_raw(pixmap.width(), pixmap.height(), bytes)
        .expect("pet: reader pixels fill their size");
    RenderImage::new(vec![Frame::new(rgba)])
}

fn shift(matrix: TransformationMatrix, (x, y): Device) -> TransformationMatrix {
    matrix.translate(point(ScaledPixels(x), ScaledPixels(y)))
}

/// A point or a shift in the window's device pixels.
type Device = (f32, f32);

/// `matrix`, after a turn of `degrees` clockwise about `pivot`.
fn turn(matrix: TransformationMatrix, pivot: Device, degrees: f32) -> TransformationMatrix {
    let turned = shift(matrix, pivot).rotate(radians(degrees.to_radians()));
    shift(turned, (-pivot.0, -pivot.1))
}

/// `matrix`, after a growth by `(x, y)` about `pivot`.
fn grow(
    matrix: TransformationMatrix,
    pivot: Device,
    (x, y): (f32, f32),
) -> TransformationMatrix {
    shift(shift(matrix, pivot).scale(size(x, y)), (-pivot.0, -pivot.1))
}

/// The SVG of `part`: its shapes in its box.
fn svg(part: &Part) -> String {
    let [x, y, w, h] = part.frame;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {w} {h}" width="{w}" height="{h}">{}</svg>"#,
        part.shapes
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use resvg::usvg;

    use super::*;

    #[test]
    fn the_reader_rasterizes_to_color() {
        let image = rasterize_reader();
        let size = image.size(0);
        assert!(size.width.0 > 100 && size.height.0 > 100, "reader has a real size");
        let bytes = image.as_bytes(0).expect("reader's first frame");
        // Some pixel is opaque and colored (not all transparent).
        assert!(
            bytes.chunks_exact(4).any(|p| p[3] > 0 && p[0] != p[1]),
            "reader rasterizes to colored pixels"
        );
    }

    #[test]
    fn every_mark_parses_and_stays_in_its_box() {
        let mut names = HashSet::new();
        for part in MARKS {
            assert!(names.insert(part.name), "{} twice", part.name);
            let tree = usvg::Tree::from_str(&svg(part), &usvg::Options::default())
                .unwrap_or_else(|error| panic!("{}: {error}", part.name));
            let drawn = tree.root().abs_stroke_bounding_box();
            let [_, _, width, height] = part.frame;
            assert!(
                drawn.left() >= 0.0
                    && drawn.top() >= 0.0
                    && drawn.right() <= width
                    && drawn.bottom() <= height,
                "{}: {drawn:?} spills out of {width} by {height}",
                part.name
            );
        }
    }

    #[test]
    fn every_feeling_has_its_mark() {
        for mark in [
            Mark::Bang,
            Mark::Z1,
            Mark::Z2,
            Mark::Heart,
            Mark::SparkleLeft,
            Mark::SparkleRight,
            Mark::Drop,
        ] {
            assert!(MARKS.iter().any(|part| part.mark == mark), "{mark:?}");
        }
    }
}
