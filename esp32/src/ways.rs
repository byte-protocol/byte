//! Ways to connect: every radio and cable the ESP32 has, each one an allowed way with a status.
//!
//! | id       | what                                                                    |
//! |----------|-------------------------------------------------------------------------|
//! | wifi_sta | joins a Wi-Fi (name and password set over the cable, `wifi_sta` command) |
//! | wifi_ap  | own hotspot `BYTE-Mesh-<id4>` (shared BYTE hotspot contract), TCP 8481   |
//! | ble      | Bluetooth LE advertising `BYTE-<id4>` with the BYTE service UUID         |
//! | espnow   | chip to chip without a router (broadcast beacon + frames)                |
//! | serial   | USB cable to the PC (the owner's control line, always on)               |
//! | sound    | speaker/microphone: no hardware on this board -> not available           |
//!
//! The allowed flags live in NVS (`ways`), switched with `{"cmd":"way","id":..,"on":..}`.
//! Relay: a line from a TCP client of the hotspot that is not a command is a frame; it goes to the
//! other TCP clients and over ESP-NOW, and is kept for the PC (`{"cmd":"frames"}`). Frames from
//! ESP-NOW go the same way. `{"cmd":"send","data":..}` from the cable sends a frame to TCP and ESP-NOW.
//! BLE only advertises (no GATT link yet).

use std::collections::{HashMap, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use esp_idf_svc::bt::ble::gap::EspBleGap;
use esp_idf_svc::bt::{Ble, BtDriver};
use esp_idf_svc::espnow::{EspNow, PeerInfo, BROADCAST};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::ipv4::{self, Ipv4Addr, Mask, RouterConfiguration, Subnet};
use esp_idf_svc::netif::{EspNetif, NetifConfiguration, NetifStack};
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use esp_idf_svc::sys;
use esp_idf_svc::wifi::config::{ScanConfig, ScanType};
use esp_idf_svc::wifi::{AccessPointConfiguration, AccessPointInfo, AuthMethod, ClientConfiguration, Configuration, EspWifi, WifiDriver};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const IDS: [&str; 6] = ["wifi_sta", "wifi_ap", "ble", "espnow", "serial", "sound"];
pub const STA: usize = 0;
pub const AP: usize = 1;
pub const BLE: usize = 2;
pub const NOW: usize = 3;
pub const SERIAL: usize = 4;
// index 5: sound

/// TCP port of the relay on the hotspot side.
pub const RELAY_PORT: u16 = 8481;
/// BYTE BLE service ("BYTEMesh" + version 1), advertised in the scan response.
pub const BLE_SERVICE: &str = "42595445-4d65-7368-0001-000000000001";
/// Channel 6: a PC that keeps its own Wi-Fi (and maybe a hotspot) often scans only busy channels; 6 is the
/// usual 2.4 GHz middle and was seen by the Windows PC where channel 1 was not (11.12.).
const AP_CHANNEL: u8 = 6;
const MAX_CLIENTS: usize = 4;
const MAX_FRAMES: usize = 16;
const MAX_FRAME: usize = 1024;
const NOW_BEACON: &[u8] = b"BYTE1|";
const NOW_FRAME: &[u8] = b"BYTEF|";
const NOW_PEER_TTL: Duration = Duration::from_secs(60);

type Gap = EspBleGap<'static, Ble, Arc<BtDriver<'static, Ble>>>;

/// The hotspot name and passphrase of the shared contract (byte-mesh/docs/HOTSPOT.md).
pub fn hotspot(id: &str) -> (String, String) {
    let ssid = format!("BYTE-Mesh-{}", id[..4].to_uppercase());
    (ssid.clone(), hotspot_pass(&ssid))
}

/// The passphrase every BYTE device computes from a hotspot name (used only where the hotspot is secured).
pub fn hotspot_pass(ssid: &str) -> String {
    let digest = Sha256::digest(format!("BYTE-Mesh-v1|{ssid}").as_bytes());
    format!("bytemesh-{}", &hex::encode(digest)[..16])
}

/// What the owner sets on the settings page (NVS blob `settings`, JSON). Everything has a factory value, so a
/// missing or unreadable blob is simply the factory setting.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    /// Shown on the page and reported in `status`; factory: empty (the page shows "BYTE <id4>").
    #[serde(default)]
    pub name: String,
    /// Pass other people's frames on between hotspot clients and ESP-NOW (the owner's cable always gets them).
    /// Factory: off (the owner 12.12.2026 08:31: relaying is off until the owner turns it on).
    #[serde(default)]
    pub relay_on: bool,
    /// Relay wage: free, or 1 BYTE per byte plus `relay_markup` percent (factory 1 %).
    #[serde(default)]
    pub relay_free: bool,
    #[serde(default = "one")]
    pub relay_markup: u8,
    /// Own hotspot without a password (the owner 11.12.2026 21:50: BYTE hotspots are open where the platform allows).
    #[serde(default = "yes")]
    pub ap_open: bool,
}

fn one() -> u8 {
    1
}
fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings { name: String::new(), relay_on: false, relay_free: false, relay_markup: 1, ap_open: true }
    }
}

/// After this long without a joined Wi-Fi the hotspot comes back by itself, even if the owner switched it off:
/// the settings page must never be out of reach.
pub const RESCUE_AFTER: Duration = Duration::from_secs(90);

pub struct Frame {
    pub way: &'static str,
    pub from: String,
    pub data: String,
}

struct Client {
    stream: TcpStream,
    peer: String,
    line: Vec<u8>,
}

/// What a TCP client sent: a command for the collector (answered by `reply`) or nothing.
pub struct RemoteCommand {
    pub client: String,
    pub line: String,
}

pub struct Ways {
    allowed: [bool; 6],
    pub id: String,
    pub ssid: String,
    pass: String,
    sta: Option<(String, String)>,
    wifi: Option<EspWifi<'static>>,
    wifi_error: Option<String>,
    sta_try: Option<Instant>,
    now: Option<EspNow<'static>>,
    now_error: Option<String>,
    now_peers: Arc<Mutex<HashMap<[u8; 6], Instant>>>,
    now_beacon: Option<Instant>,
    gap: Option<Gap>,
    ble_error: Option<String>,
    ble_advertising: bool,
    listener: Option<TcpListener>,
    clients: Vec<Client>,
    inbox: Arc<Mutex<VecDeque<Frame>>>,
    now_fresh: Arc<Mutex<VecDeque<Frame>>>,
    pub serial_seen: Option<Instant>,
    pub settings: Settings,
    /// The hotspot runs although the owner switched it off: no Wi-Fi was reached (or the BOOT button asked for it).
    pub rescue: bool,
    /// Networks of the last scan: (ssid, secured), so `join` knows whether a BYTE hotspot needs the computed password.
    seen: Vec<(String, bool)>,
    // Background scan (`scan`, `scan_step`): next channel to start, a channel scan running, pause between channels,
    // what was found so far, the last error, when the last scan finished.
    scan_next: Option<u8>,
    scan_busy: bool,
    scan_pause: Option<Instant>,
    scan_found: Vec<AccessPointInfo>,
    scan_error: Option<String>,
    scan_finished: Option<Instant>,
}

fn mac() -> [u8; 6] {
    let mut m = [0u8; 6];
    unsafe { sys::esp_efuse_mac_get_default(m.as_mut_ptr()) };
    m
}

fn push(inbox: &Mutex<VecDeque<Frame>>, f: Frame) {
    let mut q = inbox.lock().unwrap();
    if q.len() >= MAX_FRAMES {
        q.pop_front();
    }
    q.push_back(f);
}

impl Ways {
    /// Reads the flags and starts every allowed way. A way that fails stays "not available" with its error;
    /// the collector keeps running over the cable.
    pub fn start(modem: Modem, sysloop: EspSystemEventLoop, part: EspDefaultNvsPartition, nvs: &EspNvs<NvsDefault>) -> Self {
        let m = mac();
        // Chip id: the device-specific half of the factory MAC first, so the first 4 characters differ per board.
        let id = hex::encode([m[3], m[4], m[5], m[0], m[1], m[2]]);
        let (ssid, pass) = hotspot(&id);
        let mut allowed = [true, true, true, true, true, false];
        let mut buf = [0u8; 6];
        if let Ok(Some(b)) = nvs.get_blob("ways", &mut buf) {
            for (i, v) in b.iter().enumerate().take(6) {
                allowed[i] = *v != 0;
            }
        }
        allowed[SERIAL] = true;
        let sta = {
            let mut b = [0u8; 200];
            nvs.get_blob("sta", &mut b).ok().flatten().and_then(|b| serde_json::from_slice::<(String, String)>(b).ok())
        };
        let settings = {
            let mut b = [0u8; 256];
            nvs.get_blob("settings", &mut b).ok().flatten().and_then(|b| serde_json::from_slice::<Settings>(b).ok()).unwrap_or_default()
        };
        let (wifi_modem, bt_modem) = modem.split();
        let mut w = Ways {
            allowed,
            id,
            ssid,
            pass,
            sta,
            wifi: None,
            wifi_error: None,
            sta_try: None,
            now: None,
            now_error: None,
            now_peers: Arc::new(Mutex::new(HashMap::new())),
            now_beacon: None,
            gap: None,
            ble_error: None,
            ble_advertising: false,
            listener: None,
            clients: vec![],
            inbox: Arc::new(Mutex::new(VecDeque::new())),
            now_fresh: Arc::new(Mutex::new(VecDeque::new())),
            serial_seen: None,
            settings,
            rescue: false,
            seen: vec![],
            scan_next: None,
            scan_busy: false,
            scan_pause: None,
            scan_found: vec![],
            scan_error: None,
            scan_finished: None,
        };
        // NVS stays free for the receipts: the Wi-Fi driver keeps its settings in RAM.
        // The hotspot's DHCP server names the ESP32 itself as DNS server (the default would be 8.8.8.8): that is
        // how a phone's connectivity check lands on the settings page (portal.rs).
        let ap_ip = Ipv4Addr::new(192, 168, 71, 1);
        let ap_conf = NetifConfiguration {
            ip_configuration: Some(ipv4::Configuration::Router(RouterConfiguration {
                subnet: Subnet { gateway: ap_ip, mask: Mask(24) },
                dhcp_enabled: true,
                dns: Some(ap_ip),
                secondary_dns: None,
            })),
            ..NetifConfiguration::wifi_default_router()
        };
        let wifi = WifiDriver::new(wifi_modem, sysloop, None)
            .and_then(|d| Ok(EspWifi::wrap_all(d, EspNetif::new(NetifStack::Sta)?, EspNetif::new_with_conf(&ap_conf)?)?));
        match wifi {
            Ok(wifi) => w.wifi = Some(wifi),
            Err(e) => w.wifi_error = Some(format!("wifi driver: {e}")),
        }
        match BtDriver::<Ble>::new(bt_modem, Some(part)).and_then(|d| EspBleGap::new(Arc::new(d))) {
            Ok(g) => w.gap = Some(g),
            Err(e) => w.ble_error = Some(format!("ble driver: {e}")),
        }
        w.apply_wifi();
        w.apply_ble();
        w
    }

    fn save(&self, nvs: &mut EspNvs<NvsDefault>) -> Result<(), String> {
        let b: Vec<u8> = self.allowed.iter().map(|&a| a as u8).collect();
        nvs.set_blob("ways", &b).map_err(|e| format!("flash: {e}"))
    }

    pub fn save_settings(&self, nvs: &mut EspNvs<NvsDefault>) -> Result<(), String> {
        let b = serde_json::to_vec(&self.settings).map_err(|e| e.to_string())?;
        nvs.set_blob("settings", &b).map_err(|e| format!("flash: {e}"))
    }

    pub fn allowed(&self, i: usize) -> bool {
        self.allowed[i]
    }

    /// `{"cmd":"name","name":..}` (at most 24 characters, empty = factory name).
    pub fn set_name(&mut self, nvs: &mut EspNvs<NvsDefault>, name: &str) -> Value {
        let name: String = name.trim().chars().take(24).collect();
        self.settings.name = name;
        match self.save_settings(nvs) {
            Ok(()) => json!({"ok": true, "name": self.settings.name}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    }

    /// `{"cmd":"relay","on":bool,"free":bool,"markup":0..100}`: pass other people's frames on, and the wage.
    pub fn set_relay(&mut self, nvs: &mut EspNvs<NvsDefault>, on: Option<bool>, free: Option<bool>, markup: Option<u64>) -> Value {
        if let Some(m) = markup {
            if m > 100 {
                return json!({"ok": false, "error": "markup is a percent, 0 to 100"});
            }
            self.settings.relay_markup = m as u8;
            self.settings.relay_free = false;
        }
        if let Some(f) = free {
            self.settings.relay_free = f;
        }
        if let Some(o) = on {
            self.settings.relay_on = o;
        }
        match self.save_settings(nvs) {
            Ok(()) => json!({"ok": true, "relay": self.relay_json()}),
            Err(e) => json!({"ok": false, "error": e}),
        }
    }

    pub fn relay_json(&self) -> Value {
        json!({"on": self.settings.relay_on, "free": self.settings.relay_free, "markup": self.settings.relay_markup})
    }

    /// `{"cmd":"hotspot","open":bool}`: own hotspot open or with the computed BYTE password.
    pub fn set_hotspot_open(&mut self, nvs: &mut EspNvs<NvsDefault>, open: bool) -> Value {
        self.settings.ap_open = open;
        if let Err(e) = self.save_settings(nvs) {
            return json!({"ok": false, "error": e});
        }
        self.apply_wifi();
        json!({"ok": true, "way": self.one(AP)})
    }

    /// `{"cmd":"join","ssid":..}`: join another BYTE hotspot seen in the last scan; the password is computed
    /// from the name when the hotspot is secured (HOTSPOT.md), none when it is open.
    pub fn join(&mut self, nvs: &mut EspNvs<NvsDefault>, ssid: &str) -> Value {
        if !ssid.starts_with("BYTE-") {
            return json!({"ok": false, "error": "not a BYTE hotspot (use wifi_sta with a password)"});
        }
        let secure = self.seen.iter().find(|(s, _)| s == ssid).map(|(_, sec)| *sec).unwrap_or(true);
        let pass = if secure { hotspot_pass(ssid) } else { String::new() };
        if !self.allowed[STA] {
            self.allowed[STA] = true;
            if let Err(e) = self.save(nvs) {
                return json!({"ok": false, "error": e});
            }
        }
        self.set_sta(nvs, ssid, &pass)
    }

    /// The hotspot comes back although the owner switched it off (not saved): the page must stay reachable.
    pub fn rescue(&mut self) {
        if self.allowed[AP] {
            return;
        }
        self.allowed[AP] = true;
        self.rescue = true;
        self.apply_wifi();
    }

    pub fn ap_ip(&self) -> Option<std::net::Ipv4Addr> {
        self.wifi.as_ref().and_then(|w| w.ap_netif().get_ip_info().ok()).map(|i| i.ip)
    }

    pub fn sta_ip(&self) -> Option<std::net::Ipv4Addr> {
        if !self.sta_connected() {
            return None;
        }
        self.wifi.as_ref().and_then(|w| w.sta_netif().get_ip_info().ok()).map(|i| i.ip)
    }

    pub fn sta_ssid(&self) -> &str {
        self.sta.as_ref().map(|(s, _)| s.as_str()).unwrap_or("")
    }

    pub fn is_sta_connected(&self) -> bool {
        self.sta_connected()
    }

    /// Forget everything the owner set (ways, network, name, relay, hotspot mode). Receipts are not touched.
    pub fn factory_reset(&mut self, nvs: &mut EspNvs<NvsDefault>) -> Result<(), String> {
        for key in ["ways", "sta", "settings"] {
            if let Err(e) = nvs.remove(key) {
                return Err(format!("flash: {e}"));
            }
        }
        Ok(())
    }

    /// Brings the Wi-Fi mode in line with the flags: AP, station, both, or only started for ESP-NOW.
    fn apply_wifi(&mut self) {
        self.now = None; // esp_now_deinit before the Wi-Fi restarts
        self.listener = None;
        self.clients.clear();
        let Some(wifi) = self.wifi.as_mut() else { return };
        let _ = wifi.stop();
        let (ap, sta, now) = (self.allowed[AP], self.allowed[STA], self.allowed[NOW]);
        if !ap && !sta && !now {
            self.wifi_error = None;
            return;
        }
        let ap_conf = AccessPointConfiguration {
            ssid: self.ssid.as_str().try_into().unwrap_or_default(),
            password: if self.settings.ap_open { Default::default() } else { self.pass.as_str().try_into().unwrap_or_default() },
            auth_method: if self.settings.ap_open { AuthMethod::None } else { AuthMethod::WPA2Personal },
            channel: AP_CHANNEL,
            max_connections: MAX_CLIENTS as u16,
            ..Default::default()
        };
        let client_conf = match (&self.sta, sta) {
            (Some((s, p)), true) => ClientConfiguration {
                ssid: s.as_str().try_into().unwrap_or_default(),
                password: p.as_str().try_into().unwrap_or_default(),
                auth_method: if p.is_empty() { AuthMethod::None } else { AuthMethod::WPA2Personal },
                ..Default::default()
            },
            _ => ClientConfiguration::default(),
        };
        // With the hotspot on, the station interface runs as well (Mixed): a scan from the settings page and a
        // later join need it; it connects only when the station way is allowed and a network is set.
        let conf = if ap { Configuration::Mixed(client_conf, ap_conf) } else { Configuration::Client(client_conf) };
        let r = wifi.set_configuration(&conf).and_then(|_| wifi.start());
        self.wifi_error = r.err().map(|e| format!("wifi: {e}"));
        if self.wifi_error.is_some() {
            return;
        }
        self.sta_try = None;
        if ap {
            match TcpListener::bind(("0.0.0.0", RELAY_PORT)).and_then(|l| l.set_nonblocking(true).map(|_| l)) {
                Ok(l) => self.listener = Some(l),
                Err(e) => self.wifi_error = Some(format!("relay port: {e}")),
            }
        }
        if now {
            self.start_now();
        }
    }

    fn start_now(&mut self) {
        let peers = self.now_peers.clone();
        let fresh = self.now_fresh.clone();
        let ifidx = if self.allowed[AP] && !self.allowed[STA] { sys::wifi_interface_t_WIFI_IF_AP } else { sys::wifi_interface_t_WIFI_IF_STA };
        let r = EspNow::take().and_then(|n| {
            n.add_peer(PeerInfo { peer_addr: BROADCAST, channel: 0, ifidx, encrypt: false, ..Default::default() })?;
            n.register_recv_cb(move |info, data| {
                let src = *info.src_addr;
                peers.lock().unwrap().insert(src, Instant::now());
                if let Some(rest) = data.strip_prefix(NOW_FRAME) {
                    let from = format!("espnow:{}", hex::encode(src));
                    push(&fresh, Frame { way: "espnow", from, data: String::from_utf8_lossy(rest).into_owned() });
                }
            })?;
            Ok(n)
        });
        match r {
            Ok(n) => {
                self.now = Some(n);
                self.now_error = None;
            }
            Err(e) => self.now_error = Some(format!("espnow: {e}")),
        }
    }

    /// Advertising: flags + name "BYTE-<id4>"; scan response: the 128-bit BYTE service UUID.
    fn apply_ble(&mut self) {
        let Some(gap) = self.gap.as_ref() else { return };
        if self.ble_advertising {
            let _ = gap.stop_advertising();
            self.ble_advertising = false;
        }
        if !self.allowed[BLE] {
            return;
        }
        let name = format!("BYTE-{}", self.id[..4].to_uppercase());
        let mut adv = vec![2u8, 0x01, 0x06, (name.len() + 1) as u8, 0x09];
        adv.extend_from_slice(name.as_bytes());
        let mut uuid: Vec<u8> = hex::decode(BLE_SERVICE.replace('-', "")).unwrap_or_default();
        uuid.reverse(); // little endian on air
        let mut rsp = vec![17u8, 0x07];
        rsp.extend_from_slice(&uuid);
        let r = gap
            .set_device_name(&name)
            .and_then(|_| gap.set_raw_adv_conf(&adv))
            .and_then(|_| gap.set_raw_scan_rsp_conf(&rsp))
            .and_then(|_| {
                // Scannable, not connectable (no GATT link yet); 100..200 ms interval.
                let mut p = sys::esp_ble_adv_params_t {
                    adv_int_min: 0xA0,
                    adv_int_max: 0x140,
                    adv_type: sys::esp_ble_adv_type_t_ADV_TYPE_SCAN_IND,
                    own_addr_type: sys::esp_ble_addr_type_t_BLE_ADDR_TYPE_PUBLIC,
                    peer_addr: [0; 6],
                    peer_addr_type: sys::esp_ble_addr_type_t_BLE_ADDR_TYPE_PUBLIC,
                    channel_map: sys::esp_ble_adv_channel_t_ADV_CHNL_ALL,
                    adv_filter_policy: sys::esp_ble_adv_filter_t_ADV_FILTER_ALLOW_SCAN_ANY_CON_ANY,
                };
                sys::esp!(unsafe { sys::esp_ble_gap_start_advertising(&mut p) })
            });
        match r {
            Ok(()) => {
                self.ble_advertising = true;
                self.ble_error = None;
            }
            Err(e) => self.ble_error = Some(format!("ble: {e}")),
        }
    }

    /// `{"cmd":"way","id":..,"on":..}`
    pub fn switch(&mut self, nvs: &mut EspNvs<NvsDefault>, id: &str, on: bool) -> Value {
        let Some(i) = IDS.iter().position(|&w| w == id) else { return json!({"ok": false, "error": "unknown way", "ways": IDS}) };
        if i == SERIAL && !on {
            return json!({"ok": false, "error": "serial is the owner's control line and stays on"});
        }
        self.allowed[i] = on;
        if i == AP {
            self.rescue = false; // the owner decided; the rescue rule starts over
        }
        if let Err(e) = self.save(nvs) {
            return json!({"ok": false, "error": e});
        }
        match i {
            STA | AP | NOW => self.apply_wifi(),
            BLE => self.apply_ble(),
            _ => {}
        }
        json!({"ok": true, "way": self.one(i)})
    }

    /// `{"cmd":"wifi_sta","ssid":..,"pass":..}`: network for the station way (cable only), empty ssid clears it.
    pub fn set_sta(&mut self, nvs: &mut EspNvs<NvsDefault>, ssid: &str, pass: &str) -> Value {
        if ssid.len() > 32 || pass.len() > 64 {
            return json!({"ok": false, "error": "ssid max 32, pass max 64"});
        }
        self.sta = (!ssid.is_empty()).then(|| (ssid.to_string(), pass.to_string()));
        let r = match &self.sta {
            Some(s) => nvs.set_blob("sta", &serde_json::to_vec(s).unwrap_or_default()),
            None => nvs.remove("sta").map(|_| ()),
        };
        if let Err(e) = r {
            return json!({"ok": false, "error": format!("flash: {e}")});
        }
        self.apply_wifi();
        json!({"ok": true, "way": self.one(STA)})
    }

    /// `{"cmd":"scan"}`: Wi-Fi networks the ESP32 sees (about 2 s); `BYTE-Mesh-*` names are other BYTE hotspots.
    pub fn scan(&mut self) -> Value {
        let Some(wifi) = self.wifi.as_mut() else { return json!({"ok": false, "error": "no wifi driver"}) };
        if self.wifi_error.is_some() || !(self.allowed[AP] || self.allowed[STA] || self.allowed[NOW]) {
            return json!({"ok": false, "error": "wifi is off (allow wifi_sta or wifi_ap)"});
        }
        let _ = wifi;
        // The scan runs in the background, one channel at a time with a pause in between (`scan_step` from the main
        // loop): during a scan the radio leaves the hotspot's channel, and a full 13-channel scan in one go (about
        // 2 s without beacons) made the phone on the hotspot drop off (12.12.); short hops of about 100 ms keep the
        // clients connected, and the main loop stays free for the relay, the DNS and the page. The answer carries
        // what is known so far and `scanning`; the page asks again until `scanning` is false.
        if !self.scanning() && self.scan_finished.map_or(true, |t| t.elapsed() > Duration::from_secs(3)) {
            self.scan_found.clear();
            self.scan_error = None;
            self.scan_next = Some(1);
            self.scan_pause = None;
        }
        self.scan_result()
    }

    fn scanning(&self) -> bool {
        self.scan_busy || self.scan_next.is_some()
    }

    fn scan_result(&self) -> Value {
        if let (true, Some(e)) = (self.scan_found.is_empty() && !self.scanning(), &self.scan_error) {
            return json!({"ok": false, "error": format!("scan: {e}"), "scanning": false});
        }
        let nets: Vec<Value> = self
            .scan_found
            .iter()
            .filter(|a| a.ssid.as_str() != self.ssid)
            .map(|a| {
                let secure = a.auth_method.is_some_and(|m| m != AuthMethod::None);
                json!({"ssid": a.ssid.as_str(), "channel": a.channel, "signal": a.signal_strength, "secure": secure, "byte": a.ssid.starts_with("BYTE-")})
            })
            .collect();
        json!({"ok": true, "networks": nets, "scanning": self.scanning()})
    }

    /// One step of the background scan (called from `poll`): collect a finished channel, then after a short pause
    /// start the next one. A network seen on several channels is kept once, with its best signal.
    fn scan_step(&mut self) {
        if !self.scanning() {
            return;
        }
        let Some(wifi) = self.wifi.as_mut() else {
            self.scan_next = None;
            self.scan_busy = false;
            return;
        };
        if self.scan_busy {
            if !wifi.is_scan_done().unwrap_or(true) {
                return;
            }
            self.scan_busy = false;
            self.scan_pause = Some(Instant::now());
            match wifi.get_scan_result() {
                Ok(found) => {
                    for a in found {
                        match self.scan_found.iter_mut().find(|b| b.ssid == a.ssid) {
                            Some(b) if b.signal_strength < a.signal_strength => *b = a,
                            Some(_) => {}
                            None => self.scan_found.push(a),
                        }
                    }
                }
                Err(e) => self.scan_error = Some(e.to_string()),
            }
            if self.scan_next.is_none() {
                self.scan_finished = Some(Instant::now());
                self.seen = self.scan_found.iter().map(|a| (a.ssid.to_string(), a.auth_method.is_some_and(|m| m != AuthMethod::None))).collect();
            }
            return;
        }
        if self.scan_pause.is_some_and(|t| t.elapsed() < Duration::from_millis(150)) {
            return;
        }
        let Some(ch) = self.scan_next else { return };
        let conf = ScanConfig {
            channel: Some(ch),
            scan_type: ScanType::Active { min: Duration::from_millis(40), max: Duration::from_millis(100) },
            show_hidden: false,
            ..Default::default()
        };
        match wifi.start_scan(&conf, false) {
            Ok(()) => {
                self.scan_busy = true;
                self.scan_next = if ch < 13 { Some(ch + 1) } else { None };
            }
            Err(e) => {
                self.scan_error = Some(e.to_string());
                self.scan_next = None;
                self.scan_finished = Some(Instant::now());
            }
        }
    }

    fn ap_stations(&self) -> usize {
        let mut list: sys::wifi_sta_list_t = unsafe { core::mem::zeroed() };
        if unsafe { sys::esp_wifi_ap_get_sta_list(&mut list) } == 0 {
            list.num as usize
        } else {
            0
        }
    }

    fn now_peer_count(&self) -> usize {
        let mut p = self.now_peers.lock().unwrap();
        p.retain(|_, t| t.elapsed() < NOW_PEER_TTL);
        p.len()
    }

    fn sta_connected(&self) -> bool {
        self.wifi.as_ref().is_some_and(|w| w.is_connected().unwrap_or(false))
    }

    fn one(&self, i: usize) -> Value {
        let allowed = self.allowed[i];
        let (status, peers, detail): (&str, usize, String) = match i {
            STA => match (&self.wifi, &self.wifi_error) {
                (None, _) => ("not available", 0, self.wifi_error.clone().unwrap_or_default()),
                _ if !allowed => ("off", 0, String::new()),
                (_, Some(e)) => ("not available", 0, e.clone()),
                _ => match &self.sta {
                    None => ("on", 0, "no network set (wifi_sta command)".into()),
                    Some((s, _)) if self.sta_connected() => {
                        let ip = self.wifi.as_ref().and_then(|w| w.sta_netif().get_ip_info().ok()).map(|i| i.ip.to_string()).unwrap_or_default();
                        ("connected", 1, format!("{s} {ip}"))
                    }
                    Some((s, _)) => ("on", 0, format!("joining {s}")),
                },
            },
            AP => match (&self.wifi, &self.wifi_error) {
                (None, _) => ("not available", 0, self.wifi_error.clone().unwrap_or_default()),
                _ if !allowed => ("off", 0, String::new()),
                (_, Some(e)) => ("not available", 0, e.clone()),
                _ => {
                    let n = self.ap_stations();
                    let ip = self.wifi.as_ref().and_then(|w| w.ap_netif().get_ip_info().ok()).map(|i| i.ip.to_string()).unwrap_or_default();
                    let detail = format!(
                        "{} {} ch{} {}:{} tcp clients {}{}",
                        self.ssid,
                        if self.settings.ap_open { "open" } else { "password" },
                        AP_CHANNEL,
                        ip,
                        RELAY_PORT,
                        self.clients.len(),
                        if self.rescue { " (rescue: on by itself)" } else { "" }
                    );
                    (if n > 0 { "connected" } else { "on" }, n, detail)
                }
            },
            BLE => match (&self.gap, &self.ble_error) {
                (None, _) => ("not available", 0, self.ble_error.clone().unwrap_or_default()),
                _ if !allowed => ("off", 0, String::new()),
                (_, Some(e)) => ("not available", 0, e.clone()),
                _ => ("on", 0, format!("advertising BYTE-{} service {}", self.id[..4].to_uppercase(), BLE_SERVICE)),
            },
            NOW => match (&self.wifi, &self.now_error) {
                (None, _) => ("not available", 0, "no wifi driver".into()),
                _ if !allowed => ("off", 0, String::new()),
                (_, Some(e)) => ("not available", 0, e.clone()),
                _ if self.now.is_none() => ("not available", 0, self.wifi_error.clone().unwrap_or_default()),
                _ => {
                    let n = self.now_peer_count();
                    (if n > 0 { "connected" } else { "on" }, n, "broadcast beacon every 5 s".into())
                }
            },
            SERIAL => {
                let c = self.serial_seen.is_some_and(|t| t.elapsed() < Duration::from_secs(15));
                (if c { "connected" } else { "on" }, c as usize, "uart0 115200".into())
            }
            _ => ("not available", 0, "no speaker or microphone on this board".into()),
        };
        json!({"id": IDS[i], "allowed": allowed, "status": status, "peers": peers, "detail": detail})
    }

    /// `{"cmd":"ways"}`
    pub fn list(&self) -> Value {
        let ways: Vec<Value> = (0..IDS.len()).map(|i| self.one(i)).collect();
        json!({"ok": true, "id": self.id, "ssid": self.ssid, "ble_name": format!("BYTE-{}", self.id[..4].to_uppercase()),
               "relay_port": RELAY_PORT, "ways": ways})
    }

    /// Compact text for the OLED status strip: A<n> hotspot clients, B advertising, N<n> ESP-NOW peers, W station joined.
    pub fn strip(&self) -> String {
        let mut s = vec![];
        if self.allowed[AP] && self.wifi_error.is_none() && self.wifi.is_some() {
            s.push(format!("A{}", self.ap_stations()));
        }
        if self.ble_advertising {
            s.push("B".into());
        }
        if self.now.is_some() {
            s.push(format!("N{}", self.now_peer_count()));
        }
        if self.allowed[STA] && self.sta_connected() {
            s.push("W".into());
        }
        s.join(" ")
    }

    pub fn radio_on(&self) -> bool {
        self.ble_advertising || self.now.is_some() || (self.wifi.is_some() && self.wifi_error.is_none() && (self.allowed[AP] || self.allowed[STA]))
    }

    pub fn radio_peers(&self) -> bool {
        (self.allowed[AP] && self.ap_stations() > 0) || (self.now.is_some() && self.now_peer_count() > 0)
    }

    /// Sends a frame to every TCP client (except `skip`) and as an ESP-NOW broadcast. Returns how many ways took it.
    pub fn send(&mut self, data: &str, skip: Option<&str>) -> usize {
        let mut n = 0;
        let line = format!("{}\n", json!({"frame": data}));
        self.clients.retain_mut(|c| {
            if Some(c.peer.as_str()) == skip {
                return true;
            }
            let ok = c.stream.write_all(line.as_bytes()).is_ok();
            n += ok as usize;
            ok
        });
        if let Some(now) = self.now.as_ref() {
            let mut f = NOW_FRAME.to_vec();
            f.extend_from_slice(data.as_bytes());
            if f.len() <= 250 && now.send(BROADCAST, &f).is_ok() {
                n += 1;
            }
        }
        n
    }

    /// `{"cmd":"frames"}`: hands the kept frames to the PC (and forgets them).
    pub fn frames(&mut self) -> Value {
        let list: Vec<Value> = self.inbox.lock().unwrap().drain(..).map(|f| json!({"way": f.way, "from": f.from, "data": f.data})).collect();
        json!({"ok": true, "frames": list})
    }

    /// Answer for a TCP client after its command was handled.
    pub fn reply(&mut self, client: &str, reply: &Value) {
        let line = format!("{reply}\n");
        self.clients.retain_mut(|c| c.peer != client || c.stream.write_all(line.as_bytes()).is_ok());
    }

    /// Called from the main loop (every ~30 ms): accepts TCP clients, reads lines, relays frames, sends the
    /// ESP-NOW beacon and retries the station. Returns the commands that TCP clients sent.
    pub fn poll(&mut self) -> Vec<RemoteCommand> {
        let mut commands = vec![];
        self.scan_step();
        if let Some(l) = self.listener.as_ref() {
            while let Ok((stream, addr)) = l.accept() {
                if self.clients.len() >= MAX_CLIENTS || stream.set_nonblocking(true).is_err() {
                    continue;
                }
                self.clients.push(Client { stream, peer: format!("tcp:{addr}"), line: vec![] });
            }
        }
        let mut frames: Vec<(String, String)> = vec![];
        let mut buf = [0u8; 512];
        self.clients.retain_mut(|c| loop {
            match c.stream.read(&mut buf) {
                Ok(0) => return false,
                Ok(n) => {
                    for &b in &buf[..n] {
                        if b == b'\n' {
                            let text = String::from_utf8_lossy(&c.line).trim().to_string();
                            c.line.clear();
                            if text.is_empty() {
                                continue;
                            }
                            let is_cmd = serde_json::from_str::<Value>(&text).ok().is_some_and(|v| v.get("cmd").is_some());
                            if is_cmd {
                                commands.push(RemoteCommand { client: c.peer.clone(), line: text });
                            } else {
                                frames.push((c.peer.clone(), text));
                            }
                        } else if c.line.len() < 16 * 1024 {
                            c.line.push(b);
                        }
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => return true,
                Err(_) => return false,
            }
        });
        // Frames between third parties (client <-> client, client <-> ESP-NOW) move only with the relay switch on;
        // the owner's cable (inbox) always gets them, that is the ESP32's own line.
        let relay = self.settings.relay_on;
        for (from, text) in frames {
            // A frame line is either {"frame": "..."} or any other text, relayed as it is.
            let data = serde_json::from_str::<Value>(&text).ok().and_then(|v| v["frame"].as_str().map(str::to_string)).unwrap_or(text);
            let data: String = data.chars().take(MAX_FRAME).collect();
            if relay {
                self.send(&data, Some(&from));
            }
            push(&self.inbox, Frame { way: "wifi_ap", from, data });
        }
        // ESP-NOW frames that arrived meanwhile go on to the TCP clients and are kept for the PC.
        let fresh: Vec<Frame> = self.now_fresh.lock().unwrap().drain(..).collect();
        for f in fresh {
            if relay {
                let line = format!("{}\n", json!({"frame": f.data}));
                self.clients.retain_mut(|c| c.stream.write_all(line.as_bytes()).is_ok());
            }
            push(&self.inbox, f);
        }
        if let Some(now) = self.now.as_ref() {
            if self.now_beacon.map_or(true, |t| t.elapsed() > Duration::from_secs(5)) {
                self.now_beacon = Some(Instant::now());
                let mut b = NOW_BEACON.to_vec();
                b.extend_from_slice(self.id.as_bytes());
                let _ = now.send(BROADCAST, &b);
            }
        }
        if self.allowed[STA] && self.sta.is_some() && self.wifi_error.is_none() && !self.sta_connected() {
            if self.sta_try.map_or(true, |t| t.elapsed() > Duration::from_secs(30)) {
                self.sta_try = Some(Instant::now());
                if let Some(w) = self.wifi.as_mut() {
                    let _ = w.connect();
                }
            }
        }
        commands
    }
}

