//! Preview of the OLED images on the PC: the same drawing functions as on the ESP32 (../esp32/src/images.rs),
//! output as raw images (128x64, one byte per pixel) into the given folder.
#[path = "../../esp32/src/images.rs"]
mod images;

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use images::*;
use std::convert::Infallible;

struct Buffer([u8; 128 * 64]);
impl OriginDimensions for Buffer {
    fn size(&self) -> Size {
        Size::new(128, 64)
    }
}
impl DrawTarget for Buffer {
    type Color = BinaryColor;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<BinaryColor>>>(&mut self, p: I) -> Result<(), Infallible> {
        for Pixel(pt, c) in p {
            if (0..128).contains(&pt.x) && (0..64).contains(&pt.y) {
                self.0[(pt.y * 128 + pt.x) as usize] = c.is_on() as u8 * 255;
            }
        }
        Ok(())
    }
}

fn save(folder: &str, name: &str, p: &Buffer) {
    std::fs::write(format!("{folder}/{name}.raw"), p.0).unwrap();
}

fn main() {
    let folder = std::env::args().nth(1).expect("folder");
    std::fs::create_dir_all(&folder).unwrap();
    for t in (0..4600u128).step_by(40) {
        let mut p = Buffer([0; 128 * 64]);
        intro(&mut p, t, false);
        save(&folder, &format!("intro_{t:04}"), &p);
        let mut p = Buffer([0; 128 * 64]);
        intro(&mut p, t, true);
        save(&folder, &format!("introc_{t:04}"), &p);
    }
    for (count, total) in [(0usize, "0"), (3, "12"), (8, "123456")] {
        for sn in 0..3 {
            let mut p = Buffer([0; 128 * 64]);
            Header { connected: sn == 0, collecting: count > 0, page: sn }.draw(&mut p);
            page(&mut p, sn, &Data { count, total, address: 0x3C, heap_kb: 142 });
            save(&folder, &format!("page{sn}_{count}"), &p);
        }
    }
    for t in [150u128, 500, 900, 1500, 3100] {
        let mut p = Buffer([0; 128 * 64]);
        Header { connected: true, collecting: true, page: 0 }.draw(&mut p);
        notice(&mut p, &Overlay::Incoming { amount: "5".into(), from: "a3f9c1".into(), total: "12".into() }, t);
        save(&folder, &format!("incoming_{t:04}"), &p);
        let mut p = Buffer([0; 128 * 64]);
        Header { connected: true, collecting: true, page: 0 }.draw(&mut p);
        notice(&mut p, &Overlay::Rejected { reason: "Signature wrong, amount forged".into() }, t);
        save(&folder, &format!("rejected_{t:04}"), &p);
    }
}
