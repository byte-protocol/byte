//! Display on the built-in OLED (SSD1306, 128x64, I2C, monochrome): intro with the BYTE mesh,
//! three pages (status with a large number, device, brand) switched by the BOOT button, and incoming
//! and rejected receipts as a short animation. Pins and address are found by trial at startup
//! (board detection); if the display is missing, the firmware keeps running without one.

use std::time::{Duration, Instant};

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use esp_idf_svc::hal::delay::TickType;
use esp_idf_svc::hal::gpio::{AnyIOPin, Input, PinDriver, Pull};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver, I2C0};
use esp_idf_svc::hal::units::Hertz;
use ssd1306::mode::BufferedGraphicsMode;
use ssd1306::prelude::*;
use ssd1306::{I2CDisplayInterface, Ssd1306};
use crate::images::{ease, intro, notice, page, ways_strip, Data, Header, Overlay, INTRO_MS, OVERLAY_MS, PAGES};

/// Known pin layouts (SDA, SCL, reset pin): Ideaspark/"ESP32 0.96 OLED" (5/4), standard (21/22),
/// Heltec/TTGO OLED (4/15 with reset on 16).
const CANDIDATES: &[(i32, i32, Option<i32>)] = &[(5, 4, None), (21, 22, None), (4, 15, Some(16))];
const ADDRESSES: &[u8] = &[0x3C, 0x3D];

const SWITCH_MS: u128 = 200;

type Panel = Ssd1306<I2CInterface<I2cDriver<'static>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>;

pub struct Display {
    panel: Option<Panel>,
    button: Option<PinDriver<'static, AnyIOPin, Input>>,
    button_was_down: bool,
    /// Last BOOT press (the settings page unlocks on it, see main.rs).
    pub pressed: Option<Instant>,
    pub found: String,
    address: u8,
    count: usize,
    total: String,
    last_command: Option<Instant>,
    overlay: Option<(Overlay, Instant)>,
    page: usize,
    switching: Option<(usize, Instant)>,
    start: Instant,
    contrast: u8,
    drawn: String,
    strip: String,
    radio_on: bool,
    radio_peers: bool,
}

impl Display {
    /// Looks for the display by trying the known pin layouts.
    pub fn detect() -> Self {
        let button = PinDriver::input(unsafe { AnyIOPin::new(0) }).ok().and_then(|mut p| p.set_pull(Pull::Up).ok().map(|_| p));
        let mut a = Display {
            panel: None,
            button,
            button_was_down: false,
            pressed: None,
            found: "no display".into(),
            address: 0,
            count: 0,
            total: "0".into(),
            last_command: None,
            overlay: None,
            page: 0,
            switching: None,
            start: Instant::now(),
            contrast: 0,
            drawn: String::new(),
            strip: String::new(),
            radio_on: false,
            radio_peers: false,
        };
        for &(sda, scl, reset) in CANDIDATES {
            if let Some(rst) = reset {
                // Heltec/TTGO: pull the reset line briefly, otherwise the display does not answer.
                if let Ok(mut p) = PinDriver::output(unsafe { AnyIOPin::new(rst) }) {
                    let _ = p.set_low();
                    std::thread::sleep(Duration::from_millis(20));
                    let _ = p.set_high();
                    std::thread::sleep(Duration::from_millis(20));
                    std::mem::forget(p);
                }
            }
            let cfg = I2cConfig::new().baudrate(Hertz(400_000));
            let Ok(mut drv) = I2cDriver::new(unsafe { I2C0::new() }, unsafe { AnyIOPin::new(sda) }, unsafe { AnyIOPin::new(scl) }, &cfg) else {
                continue;
            };
            let adr = ADDRESSES.iter().copied().find(|&ad| drv.write(ad, &[0x00, 0xAE], TickType::new_millis(50).ticks()).is_ok());
            let Some(adr) = adr else { continue };
            let ifc = I2CDisplayInterface::new_custom_address(drv, adr);
            let mut s = Ssd1306::new(ifc, DisplaySize128x64, DisplayRotation::Rotate0).into_buffered_graphics_mode();
            if s.init().is_ok() {
                let _ = s.set_brightness(Brightness::custom(0x1, 0));
                a.found = format!("ssd1306 0x{adr:02X} sda={sda} scl={scl}");
                a.address = adr;
                a.panel = Some(s);
                break;
            }
        }
        a.start = Instant::now();
        a.draw(true);
        a
    }

    pub fn present(&self) -> bool {
        self.panel.is_some()
    }

    pub fn command(&mut self) {
        self.last_command = Some(Instant::now());
    }

    pub fn state(&mut self, count: usize, total: String) {
        self.count = count;
        self.total = total;
    }

    /// Ways to connect for the status strip (text, any radio way on, a radio peer connected).
    pub fn ways(&mut self, strip: String, on: bool, peers: bool) {
        self.strip = strip;
        self.radio_on = on;
        self.radio_peers = peers;
    }

    pub fn incoming(&mut self, amount: &str, from: &str) {
        let o = Overlay::Incoming { amount: amount.into(), from: from.into(), total: self.total.clone() };
        self.overlay = Some((o, Instant::now()));
    }

    /// Stored receipt without a chip: no check mark, "not paid yet".
    pub fn unverified(&mut self, amount: &str, from: &str) {
        self.overlay = Some((Overlay::Unverified { amount: amount.into(), from: from.into() }, Instant::now()));
    }

    pub fn rejected(&mut self, reason: &str) {
        self.overlay = Some((Overlay::Rejected { reason: reason.into() }, Instant::now()));
    }

    /// BOOT button (GPIO0, to ground): one press skips the intro and a notice, otherwise next page.
    fn check_button(&mut self) {
        let Some(t) = self.button.as_ref() else { return };
        let down = t.is_low();
        let pressed = down && !self.button_was_down;
        self.button_was_down = down;
        if !pressed {
            return;
        }
        self.pressed = Some(Instant::now());
        if self.start.elapsed().as_millis() < INTRO_MS {
            self.start -= Duration::from_millis(INTRO_MS as u64);
        } else if self.overlay.is_some() {
            self.overlay = None;
        } else {
            let old = self.page;
            self.page = (self.page + 1) % PAGES;
            self.switching = Some((old, Instant::now()));
        }
    }

    /// Draws only when something changed or an animation is running (a flush costs
    /// about 25 ms on the I2C bus).
    pub fn draw(&mut self, force: bool) {
        self.check_button();
        if self.overlay.as_ref().is_some_and(|(_, t)| t.elapsed().as_millis() > OVERLAY_MS) {
            self.overlay = None;
        }
        if self.switching.is_some_and(|(_, t)| t.elapsed().as_millis() > SWITCH_MS) {
            self.switching = None;
        }
        let intro_t = self.start.elapsed().as_millis();
        let animated = intro_t < INTRO_MS || self.overlay.is_some() || self.switching.is_some();
        let connected = self.last_command.is_some_and(|t| t.elapsed() < Duration::from_secs(15));
        let key = format!("{}{}{}{}{}|{}{}{}", self.page, self.count, self.total, connected, intro_t / 2000 * (self.page == 1) as u128, self.strip, self.radio_on, self.radio_peers);
        if !animated && !force && key == self.drawn {
            return;
        }
        self.drawn = key;
        let Some(mut s) = self.panel.take() else { return };
        s.clear_buffer();
        if intro_t < INTRO_MS {
            // Soft fade-in via the contrast
            let target = (intro_t * 255 / 500).min(255) as u8 & 0xF0;
            if target != self.contrast {
                self.contrast = target;
                let _ = s.set_brightness(Brightness::custom(0x1, target.max(1)));
            }
            intro(&mut s, intro_t, connected);
        } else {
            if self.contrast != 0xF0 {
                self.contrast = 0xF0;
                let _ = s.set_brightness(Brightness::custom(0xF, 0xCF));
            }
            let header = Header { connected, collecting: self.count > 0, page: self.page };
            header.draw(&mut s);
            ways_strip(&mut s, &self.strip, self.radio_on, self.radio_peers);
            if let Some((o, t)) = &self.overlay {
                notice(&mut s, o, t.elapsed().as_millis());
            } else {
                let d = Data { count: self.count, total: &self.total, address: self.address, heap_kb: unsafe { esp_idf_svc::sys::esp_get_free_heap_size() } / 1024 };
                match self.switching {
                    Some((old, t)) => {
                        let f = ease(t.elapsed().as_millis() as f32 / SWITCH_MS as f32);
                        let shift = (-f * 128.0) as i32;
                        page(&mut s.translated(Point::new(shift, 0)), old, &d);
                        page(&mut s.translated(Point::new(shift + 128, 0)), self.page, &d);
                    }
                    None => page(&mut s, self.page, &d),
                }
            }
        }
        let _ = s.flush();
        self.panel = Some(s);
    }
}
