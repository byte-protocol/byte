//! Drawing for the OLED (128x64, monochrome) without any hardware dependency: intro, pages, notices.
//! It therefore also runs on the PC (preview tool), not only on the ESP32.

use embedded_graphics::image::{Image, ImageRaw};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Circle, Line, PrimitiveStyle, Rectangle, RoundedRectangle};
use u8g2_fonts::types::{FontColor, HorizontalAlignment, VerticalPosition};
use u8g2_fonts::{fonts, FontRenderer};

/// The panel is two-coloured: the top 16 pixel rows are fixed yellow, the rest fixed blue. Nothing may straddle the
/// border: the status strip lives in y 0..14, everything else starts at BLUE_TOP, rows 15 and 16 stay empty.
pub const BLUE_TOP: i32 = 17;

/// Round BYTE symbol (ring with the mesh inside), 40x40, 1 bit, made by tools/build_logo.py.
const LOGO: &[u8] = include_bytes!("logo.bin");
const LOGO_WIDTH: u32 = 40;
const LOGO_X: i32 = 8;
const LOGO_Y: i32 = 20;

pub const PAGES: usize = 3;
const MAX_SLOTS: usize = 8;
pub const OVERLAY_MS: u128 = 3300;

// Fonts: a large digit font, a title font, a text font and a small font.
const DIGITS: FontRenderer = FontRenderer::new::<fonts::u8g2_font_logisoso28_tn>().with_ignore_unknown_chars(true);
const TITLE: FontRenderer = FontRenderer::new::<fonts::u8g2_font_logisoso20_tr>().with_ignore_unknown_chars(true);
const MEDIUM: FontRenderer = FontRenderer::new::<fonts::u8g2_font_helvB12_tf>().with_ignore_unknown_chars(true);
const TEXT: FontRenderer = FontRenderer::new::<fonts::u8g2_font_helvB08_tf>().with_ignore_unknown_chars(true);
const ROW: FontRenderer = FontRenderer::new::<fonts::u8g2_font_6x10_tf>().with_ignore_unknown_chars(true);
const SMALL: FontRenderer = FontRenderer::new::<fonts::u8g2_font_5x7_tf>().with_ignore_unknown_chars(true);

// Pixel icons, 9x9, '#' = pixel on.
const IC_PLUG: [&str; 9] = ["..#...#..", "..#...#..", ".#######.", ".#######.", ".#######.", "..#####..", "....#....", "....#....", "....#...."];
const IC_RADIO: [&str; 9] = ["..#####..", ".#.....#.", "#..###..#", "..#...#..", "....#....", "...###...", "...###...", "....#....", "........."];
const IC_COLLECTOR: [&str; 9] = ["....#....", "....#....", "..#.#.#..", "...###...", "....#....", "#.......#", "#.......#", "#.......#", "#########"];


pub enum Overlay {
    Incoming { amount: String, from: String, total: String },
    /// Receipt stored, but without a hardware chip: not money yet until the owner checks it online (no check mark).
    Unverified { amount: String, from: String },
    Rejected { reason: String },
}

pub struct Data<'a> {
    pub count: usize,
    pub total: &'a str,
    pub address: u8,
    pub heap_kb: u32,
}

pub struct Header {
    pub connected: bool,
    pub collecting: bool,
    pub page: usize,
}

pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

fn stroke() -> PrimitiveStyle<BinaryColor> {
    PrimitiveStyle::with_stroke(BinaryColor::On, 1)
}

fn filled(c: BinaryColor) -> PrimitiveStyle<BinaryColor> {
    PrimitiveStyle::with_fill(c)
}

fn text<D: DrawTarget<Color = BinaryColor>>(d: &mut D, f: &FontRenderer, t: &str, x: i32, y: i32, h: HorizontalAlignment) {
    let _ = f.render_aligned(t, Point::new(x, y), VerticalPosition::Top, h, FontColor::Transparent(BinaryColor::On), d);
}

fn left<D: DrawTarget<Color = BinaryColor>>(d: &mut D, f: &FontRenderer, t: &str, x: i32, y: i32) {
    text(d, f, t, x, y, HorizontalAlignment::Left);
}

fn right<D: DrawTarget<Color = BinaryColor>>(d: &mut D, f: &FontRenderer, t: &str, x: i32, y: i32) {
    text(d, f, t, x, y, HorizontalAlignment::Right);
}

fn center<D: DrawTarget<Color = BinaryColor>>(d: &mut D, f: &FontRenderer, t: &str, x: i32, y: i32) {
    text(d, f, t, x, y, HorizontalAlignment::Center);
}

/// Draws a 9x9 icon; `color` Off for inverted display on a filled background.
fn icon<D: DrawTarget<Color = BinaryColor>>(d: &mut D, image: &[&str; 9], x: i32, y: i32, color: BinaryColor) {
    let pixels = image.iter().enumerate().flat_map(|(ry, row)| {
        row.bytes().enumerate().filter(|(_, c)| *c == b'#').map(move |(rx, _)| Pixel(Point::new(x + rx as i32, y + ry as i32), color))
    });
    let _ = d.draw_iter(pixels);
}

fn rounded<D: DrawTarget<Color = BinaryColor>>(d: &mut D, x: i32, y: i32, w: u32, h: u32, r: u32, st: PrimitiveStyle<BinaryColor>) {
    let _ = RoundedRectangle::with_equal_corners(Rectangle::new(Point::new(x, y), Size::new(w, h)), Size::new(r, r)).into_styled(st).draw(d);
}

fn line<D: DrawTarget<Color = BinaryColor>>(d: &mut D, a: (i32, i32), b: (i32, i32), thickness: u32) {
    let _ = Line::new(Point::new(a.0, a.1), Point::new(b.0, b.1)).into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, thickness)).draw(d);
}

impl Header {
    /// Header row: three icons (connection, audio/radio, collector) and three page dots, y 0..13.
    pub fn draw<D: DrawTarget<Color = BinaryColor>>(&self, d: &mut D) {
        // Active icons are drawn inverted on a filled, rounded field
        let fields: [(&[&str; 9], bool); 3] = [(&IC_PLUG, self.connected), (&IC_RADIO, false), (&IC_COLLECTOR, self.collecting)];
        for (i, (image, active)) in fields.iter().enumerate() {
            let x = 3 + i as i32 * 15;
            if *active {
                rounded(d, x - 1, 0, 11, 11, 3, filled(BinaryColor::On));
                icon(d, image, x, 1, BinaryColor::Off);
            } else {
                icon(d, image, x, 1, BinaryColor::On);
            }
        }
        // This device has no radio or audio: crossed out instead of pretended
        line(d, (19, 10), (27, 2), 1);
        for i in 0..PAGES {
            let x = 100 + i as i32 * 9;
            if i == self.page {
                rounded(d, x, 4, 7, 3, 1, filled(BinaryColor::On));
            } else {
                let _ = Rectangle::new(Point::new(x + 2, 4), Size::new(3, 3)).into_styled(stroke()).draw(d);
            }
        }
    }
}

/// Content of a page in the area y 15..63; `d` may be shifted sideways.
/// Ways to connect in the status strip, drawn over the header: the radio icon (crossed out = no radio way on,
/// plain = on, inverted = a peer is connected) and a short text such as "A1 B N0 W" (see `ways::Ways::strip`).
/// Kept apart from `Header` so the preview (`../esp32-preview`) keeps its header unchanged.
pub fn ways_strip<D: DrawTarget<Color = BinaryColor>>(d: &mut D, strip: &str, on: bool, peers: bool) {
    let x = 3 + 15;
    let _ = Rectangle::new(Point::new(x - 1, 0), Size::new(11, 12)).into_styled(filled(BinaryColor::Off)).draw(d);
    if peers {
        rounded(d, x - 1, 0, 11, 11, 3, filled(BinaryColor::On));
        icon(d, &IC_RADIO, x, 1, BinaryColor::Off);
    } else {
        icon(d, &IC_RADIO, x, 1, BinaryColor::On);
        if !on {
            line(d, (19, 10), (27, 2), 1);
        }
    }
    left(d, &SMALL, strip, 50, 2);
}

pub fn page<D: DrawTarget<Color = BinaryColor>>(d: &mut D, nr: usize, dat: &Data) {
    match nr {
        0 => {
            // Large number: collected receipts
            left(d, &DIGITS, &dat.count.to_string(), 8, 20);
            left(d, &TEXT, "Receipts", 8, 51);
            rounded(d, 68, 18, 57, 44, 5, stroke());
            left(d, &SMALL, "TOTAL", 74, 22);
            let f = if dat.total.len() > 5 { &TEXT } else { &MEDIUM };
            left(d, f, dat.total, 74, 31);
            left(d, &SMALL, &format!("SLOTS {}/{}", dat.count, MAX_SLOTS), 74, 45);
            for i in 0..MAX_SLOTS {
                let r = Rectangle::new(Point::new(74 + i as i32 * 6, 54), Size::new(5, 5));
                if i < dat.count {
                    let _ = r.into_styled(filled(BinaryColor::On)).draw(d);
                } else {
                    let _ = r.into_styled(stroke()).draw(d);
                }
            }
        }
        1 => {
            let heap = dat.heap_kb;
            let rows = [
                ("ROLE", "Collector".to_string()),
                ("TOTAL", dat.total.to_string()),
                ("DISPLAY", format!("SSD1306 {:02X}", dat.address)),
                ("MEMORY", format!("{heap} KB free")),
            ];
            for (i, (name, value)) in rows.iter().enumerate() {
                let y = 18 + i as i32 * 12;
                left(d, &SMALL, name, 6, y + 2);
                right(d, &TEXT, value, 121, y);
                for x in (6..122).step_by(3) {
                    let _ = d.draw_iter([Pixel(Point::new(x, y + 11), BinaryColor::On)]);
                }
            }
        }
        _ => {
            logo_half(d, 12, 24);
            center(d, &TITLE, "BYTE", 84, 20);
            center(d, &TEXT, "Collector", 84, 43);
            center(d, &SMALL, "Not online. On BYTE.", 64, 55);
        }
    }
}

/// Draw target that lets only a share of the pixels through (4x4 Bayer pattern): a soft fade on a 1-bit display.
/// Pixels outside `top..=bottom` are dropped, so animations never reach across the yellow/blue border.
struct Fade<'a, D> {
    inner: &'a mut D,
    /// 0 = nothing, 16 = everything
    level: u32,
    top: i32,
    bottom: i32,
}

const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

impl<D: DrawTarget<Color = BinaryColor>> OriginDimensions for Fade<'_, D> {
    fn size(&self) -> Size {
        self.inner.bounding_box().size
    }
}

impl<D: DrawTarget<Color = BinaryColor>> DrawTarget for Fade<'_, D> {
    type Color = BinaryColor;
    type Error = D::Error;
    fn draw_iter<I: IntoIterator<Item = Pixel<BinaryColor>>>(&mut self, pixels: I) -> Result<(), D::Error> {
        let (level, top, bottom) = (self.level, self.top, self.bottom);
        self.inner.draw_iter(
            pixels
                .into_iter()
                .filter(move |Pixel(p, _)| p.y >= top && p.y <= bottom && BAYER[(p.y & 3) as usize][(p.x & 3) as usize] < level),
        )
    }
}

fn fade_level(t: f32, start: f32, len: f32) -> u32 {
    (ease((t - start) / len) * 16.0).round() as u32
}

/// Length of the start animation; the last part is the calm idle screen.
pub const INTRO_MS: u128 = 4600;

/// Centres of the three mesh nodes in the logo (same geometry as tools/build_logo.py).
const NODES: [(f32, f32); 3] = [(17.6, 34.4), (39.2, 32.8), (28.8, 51.2)];
/// Where the nodes fly in from.
const NODE_FROM: [(f32, f32); 3] = [(112.0, 25.0), (121.0, 56.0), (74.0, 60.0)];
const RING_CENTER: (i32, i32) = (28, 40);

fn node<D: DrawTarget<Color = BinaryColor>>(d: &mut D, x: f32, y: f32, grow: f32) {
    let c = Point::new(x.round() as i32, y.round() as i32);
    let _ = Circle::with_center(c, (2.0 + 6.0 * grow) as u32).into_styled(filled(BinaryColor::On)).draw(d);
    if grow > 0.8 {
        let _ = Circle::with_center(c, 3).into_styled(filled(BinaryColor::Off)).draw(d);
    }
}

/// Soft pulse ring around the symbol: `p` runs 0..1, the ring grows and fades out.
fn pulse<D: DrawTarget<Color = BinaryColor>>(d: &mut Fade<'_, D>, p: f32) {
    let r = 22.0 + 14.0 * p;
    d.level = ((1.0 - p) * 14.0).round() as u32;
    if d.level > 0 {
        let _ = Circle::with_center(Point::new(RING_CENTER.0, RING_CENTER.1), (r * 2.0) as u32).into_styled(stroke()).draw(d);
    }
}

/// Status strip in the yellow band (y 0..14): small BYTE wordmark left, connection dot and text, signal bars right.
fn strip<D: DrawTarget<Color = BinaryColor>>(d: &mut D, t: f32, connected: bool) {
    let mut f = Fade { inner: d, level: fade_level(t, 100.0, 400.0), top: 0, bottom: 14 };
    left(&mut f, &TEXT, "BYTE", 3, 3);
    // Signal bars light up one after the other; without a connection they run as a searching wave
    f.level = fade_level(t, 500.0, 400.0);
    let phase = (t / 300.0) as i32 % 6;
    for i in 0..4i32 {
        let h = 3 + 2 * i;
        let lit = if connected { t > 700.0 + 150.0 * i as f32 } else { phase > i && phase < 5 };
        let r = if lit { Rectangle::new(Point::new(110 + 3 * i, 12 - h), Size::new(2, h as u32)) } else { Rectangle::new(Point::new(110 + 3 * i, 11), Size::new(2, 1)) };
        let _ = r.into_styled(filled(BinaryColor::On)).draw(&mut f);
    }
    f.level = fade_level(t, 900.0, 400.0);
    if connected {
        let _ = Circle::with_center(Point::new(67, 7), 5).into_styled(filled(BinaryColor::On)).draw(&mut f);
        left(&mut f, &SMALL, "on BYTE", 73, 4);
    } else {
        if ((t - 900.0).max(0.0) / 400.0) as u32 % 2 == 0 {
            let _ = Circle::with_center(Point::new(67, 7), 5).into_styled(stroke()).draw(&mut f);
        }
        left(&mut f, &SMALL, "waiting", 73, 4);
    }
}

/// Start animation in the blue area: three nodes fly in and connect into a mesh, the round BYTE symbol appears with a
/// pulse, then the wordmark slides in. After that the symbol breathes (pulse rings) as idle screen.
pub fn intro<D: DrawTarget<Color = BinaryColor>>(d: &mut D, t: u128, connected: bool) {
    let t = t as f32;
    strip(d, t, connected);
    let mut f = Fade { inner: &mut *d, level: 16, top: BLUE_TOP, bottom: 63 };

    // Phase 1 (0..1250 ms): nodes fly in, edges between them stretch
    if t < 1250.0 {
        let mut pos = [(0.0f32, 0.0f32); 3];
        let mut grow = [0.0f32; 3];
        for i in 0..3 {
            let k = ease((t - 150.0 * i as f32) / 800.0);
            grow[i] = ease((t - 150.0 * i as f32) / 250.0);
            pos[i] = (NODE_FROM[i].0 + (NODES[i].0 - NODE_FROM[i].0) * k, NODE_FROM[i].1 + (NODES[i].1 - NODE_FROM[i].1) * k);
        }
        f.level = if t > 1000.0 { 16 - fade_level(t, 1000.0, 250.0) } else { 16 };
        for (a, b, start) in [(0usize, 1usize, 350.0f32), (1, 2, 550.0), (2, 0, 750.0)] {
            if t > start {
                let p = ease((t - start) / 300.0);
                let (ax, ay) = pos[a];
                let (bx, by) = pos[b];
                line(&mut f, (ax as i32, ay as i32), ((ax + (bx - ax) * p) as i32, (ay + (by - ay) * p) as i32), 1);
            }
        }
        f.level = 16;
        for i in 0..3 {
            if grow[i] > 0.0 {
                node(&mut f, pos[i].0, pos[i].1, grow[i]);
            }
        }
    }
    // Phase 2: the round symbol fades in over the mesh, the pulse runs outwards
    if t >= 1000.0 {
        f.level = fade_level(t, 1000.0, 300.0);
        let _ = Image::new(&ImageRaw::<BinaryColor>::new(LOGO, LOGO_WIDTH), Point::new(LOGO_X, LOGO_Y)).draw(&mut f);
    }
    if t > 1250.0 && t < 1950.0 {
        pulse(&mut f, (t - 1250.0) / 700.0);
    }
    // Phase 3: wordmark slides in
    if t > 1300.0 {
        let k = ease((t - 1300.0) / 600.0);
        let x = 64 + (22.0 * (1.0 - k)) as i32;
        f.level = fade_level(t, 1300.0, 600.0);
        left(&mut f, &TITLE, "BYTE", x, 21);
        f.level = fade_level(t, 1700.0, 400.0);
        let w = (ease((t - 1700.0) / 500.0) * 46.0) as i32;
        if w > 0 {
            line(&mut f, (65, 46), (65 + w, 46), 1);
        }
        f.level = fade_level(t, 1900.0, 500.0);
        left(&mut f, &TEXT, "Collector", 64, 50);
    }
    // Idle: calm pulse every 1.6 s
    if t > 2600.0 {
        let p = ((t - 2600.0) % 1600.0) / 1600.0;
        if p < 0.75 {
            pulse(&mut f, p / 0.75);
        }
    }
}

/// Incoming (check mark, amount, sender) or rejection (cross, reason) as a notice in the blue area (y 17..63); the
/// yellow status strip stays untouched. The notice slides in from below and out downwards, clipped at the border.
pub fn notice<D: DrawTarget<Color = BinaryColor>>(s: &mut D, o: &Overlay, t: u128) {
    let tf = t as f32;
    let enter = ease(tf / 300.0);
    let exit = if t > OVERLAY_MS - 300 { ease((tf - (OVERLAY_MS - 300) as f32) / 300.0) } else { 0.0 };
    let dy = ((1.0 - enter) * 47.0 + exit * 47.0) as i32;
    let mut clip = Fade { inner: s, level: 16, top: BLUE_TOP, bottom: 63 };
    let frame = PrimitiveStyle::with_stroke(BinaryColor::On, 2);
    match o {
        Overlay::Incoming { amount, from, total } => {
            let mut d = clip.translated(Point::new(0, dy));
            rounded(&mut d, 0, BLUE_TOP, 128, 47, 8, frame);
            let _ = Circle::with_center(Point::new(21, 40), 26).into_styled(frame).draw(&mut d);
            line(&mut d, (13, 40), (19, 46), 3);
            line(&mut d, (19, 46), (30, 34), 3);
            // The ring runs outwards from the check mark and stays left of the text
            if t > 300 && t < 1100 {
                let r = 15 + ((tf - 300.0) / 800.0 * 6.0) as u32;
                let _ = Circle::with_center(Point::new(21, 40), r * 2).into_styled(stroke()).draw(&mut d);
            }
            left(&mut d, &TITLE, &format!("+{amount}"), 46, 21);
            left(&mut d, &TEXT, &format!("from {from}"), 46, 42);
            left(&mut d, &SMALL, &format!("TOTAL {total}"), 46, 54);
        }
        Overlay::Unverified { amount, from } => {
            let mut d = clip.translated(Point::new(0, dy));
            rounded(&mut d, 0, BLUE_TOP, 128, 47, 8, frame);
            let _ = Circle::with_center(Point::new(18, 29), 18).into_styled(frame).draw(&mut d);
            left(&mut d, &MEDIUM, "?", 14, 23);
            left(&mut d, &MEDIUM, "Not paid yet", 34, 21);
            left(&mut d, &ROW, &format!("{amount} unchecked"), 8, 41);
            left(&mut d, &ROW, &format!("no chip, {from}"), 8, 51);
        }
        Overlay::Rejected { reason } => {
            let wobble = if t < 400 && (t / 50) % 2 == 0 { 3 } else if t < 400 { -3 } else { 0 };
            let mut d = clip.translated(Point::new(wobble, dy));
            rounded(&mut d, 0, BLUE_TOP, 128, 47, 8, frame);
            let _ = Circle::with_center(Point::new(18, 29), 18).into_styled(frame).draw(&mut d);
            line(&mut d, (14, 25), (22, 33), 2);
            line(&mut d, (22, 25), (14, 33), 2);
            left(&mut d, &MEDIUM, "Rejected", 34, 21);
            for (i, l) in wrap(reason, 20).iter().take(2).enumerate() {
                left(&mut d, &ROW, l, 8, 41 + 10 * i as i32);
            }
        }
    }
}

fn wrap(t: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for word in t.split_whitespace() {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.chars().take(width).collect()),
        }
    }
    lines
}

/// Mesh at half size (32x28): a pixel is on when at least two of the four source pixels are on.
fn logo_half<D: DrawTarget<Color = BinaryColor>>(d: &mut D, x: i32, y: i32) {
    let row = (LOGO_WIDTH / 8) as usize;
    let on_at = |px: usize, py: usize| LOGO[py * row + px / 8] & (0x80 >> (px % 8)) != 0;
    let height = LOGO.len() / row;
    let pixels = (0..height / 2).flat_map(|ry| (0..LOGO_WIDTH as usize / 2).map(move |rx| (rx, ry))).filter_map(|(rx, ry)| {
        let n = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().filter(|(dx, dy)| on_at(rx * 2 + dx, ry * 2 + dy)).count();
        (n >= 2).then(|| Pixel(Point::new(x + rx as i32, y + ry as i32), BinaryColor::On))
    });
    let _ = d.draw_iter(pixels);
}
