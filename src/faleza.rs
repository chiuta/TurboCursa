//! Faleza: an endless courier run along the sea front of an invented harbour town at sunset.
//! Three lanes; jump, duck, ramps; shells to collect; a score multiplier; rounds of three
//! missions that raise the starting multiplier; outfits unlocked by the shells collected.
//! All names, art and layouts are original and drawn here from simple shapes.
use crate::game::Input;
use crate::i18n::{lang, Lang};
use crate::rng::Rng;
use crate::{font, H, W};

pub const LANE_W: f32 = 1.0;
/// Seconds of a jump and of a duck.
pub const JUMP_T: f32 = 0.72;
pub const SLIDE_T: f32 = 0.70;
const RAMP_T: f32 = 3.0;
const SPEED0: f32 = 16.0;
const SPEED_MAX: f32 = 38.0;
const VIEW: f32 = 110.0;
pub const POWER_T: f32 = 8.0;
/// Metres of one dusk - night - dawn cycle.
pub const DAY_M: f32 = 1800.0;
pub const TOP_N: usize = 5;
pub const MAX_RANK: u32 = 10;
pub const OUTFITS: usize = 4;
/// Shells (all runs together) needed for each outfit.
pub const UNLOCK: [u32; OUTFITS] = [0, 100, 400, 1000];
/// (jacket, helmet) of each outfit.
const COLORS: [(u32, u32); OUTFITS] = [
    (0x1fa6a0, 0xffd166),
    (0x7b5cd6, 0xf2f2f2),
    (0xd7263d, 0x222244),
    (0xffc83d, 0xffffff),
];

/// What can lie in a lane.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// low barrier: jump it
    Barrier,
    /// hanging laundry line: duck under it
    Line,
    /// parked van: change lane
    Van,
    Shell,
    /// a delivery ramp: ride it for a stretch above the obstacles
    Ramp,
    /// pick-ups: pull shells from every lane, survive one hit, double the points
    Magnet,
    Shield,
    Double,
}

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub z: f32,
    pub lane: i32,
    pub kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Run,
    Paused,
    Over,
}

#[derive(Clone, Copy, Debug)]
pub struct Mission {
    /// 0 shells, 1 metres, 2 points, 3 jumps, 4 ducks
    pub kind: u8,
    pub target: u32,
}

pub fn missions(rank: u32) -> [Mission; 3] {
    let r = rank.min(MAX_RANK);
    let third = match r % 3 {
        0 => Mission {
            kind: 2,
            target: 500 + 400 * r,
        },
        1 => Mission {
            kind: 3,
            target: 5 + r,
        },
        _ => Mission {
            kind: 4,
            target: 4 + r,
        },
    };
    [
        Mission {
            kind: 0,
            target: 25 + 10 * r,
        },
        Mission {
            kind: 1,
            target: 300 + 150 * r,
        },
        third,
    ]
}

pub struct Faleza {
    pub screen: Screen,
    pub things: Vec<Thing>,
    /// metres run
    pub dist: f32,
    pub lane: i32,
    x: f32,
    pub jump_t: f32,
    pub slide_t: f32,
    pub ramp_t: f32,
    pub magnet_t: f32,
    pub shield: bool,
    pub double_t: f32,
    /// short immunity after the shield breaks
    safe_t: f32,
    /// best scores, highest first
    pub top: [u32; TOP_N],
    pub shells: u32,
    score_f: f32,
    pub jumps: u32,
    pub slides: u32,
    pub done: [bool; 3],
    pub rank: u32,
    pub best: u32,
    pub bank: u32,
    pub outfit: usize,
    pub tips: bool,
    next_z: f32,
    rng: Rng,
    prev: Input,
    prev_enter: bool,
    anim: f32,
    over_t: f32,
    dirty: bool,
}

impl Faleza {
    pub fn new(seed: u64, save: Option<&str>) -> Faleza {
        let mut f = Faleza {
            screen: Screen::Menu,
            things: Vec::new(),
            dist: 0.0,
            lane: 0,
            x: 0.0,
            jump_t: 0.0,
            slide_t: 0.0,
            ramp_t: 0.0,
            magnet_t: 0.0,
            shield: false,
            double_t: 0.0,
            safe_t: 0.0,
            top: [0; TOP_N],
            shells: 0,
            score_f: 0.0,
            jumps: 0,
            slides: 0,
            done: [false; 3],
            rank: 0,
            best: 0,
            bank: 0,
            outfit: 0,
            tips: true,
            next_z: 30.0,
            rng: Rng::new(seed ^ 0xFA1E_2A00),
            prev: Input::default(),
            prev_enter: false,
            anim: 0.0,
            over_t: 0.0,
            dirty: false,
        };
        if let Some(s) = save {
            f.load(s);
        }
        f
    }

    /// `FZ1;best;bank;rank;outfit;tips[;s1,s2,..]`. Hostile text is refused; numbers are clamped.
    pub fn load(&mut self, s: &str) -> bool {
        let p: Vec<&str> = s.trim().split(';').collect();
        if !(6..=7).contains(&p.len()) || p[0] != "FZ1" {
            return false;
        }
        let n: Vec<u32> = p[1..6].iter().filter_map(|v| v.parse().ok()).collect();
        if n.len() != 5 {
            return false;
        }
        self.best = n[0];
        self.bank = n[1];
        self.rank = n[2].min(MAX_RANK);
        let o = (n[3] as usize).min(OUTFITS - 1);
        self.outfit = if self.bank >= UNLOCK[o] { o } else { 0 };
        self.tips = n[4] != 0;
        self.top = [0; TOP_N];
        match p.get(6) {
            Some(list) => {
                for (slot, v) in self.top.iter_mut().zip(list.split(',')) {
                    *slot = v.parse().unwrap_or(0);
                }
            }
            None => self.top[0] = self.best,
        }
        self.top.sort_unstable_by(|a, b| b.cmp(a));
        true
    }

    pub fn save(&self) -> String {
        format!(
            "FZ1;{};{};{};{};{};{}",
            self.best,
            self.bank,
            self.rank,
            self.outfit,
            u8::from(self.tips),
            self.top.map(|v| v.to_string()).join(",")
        )
    }

    pub fn take_save(&mut self) -> Option<String> {
        std::mem::take(&mut self.dirty).then(|| self.save())
    }

    pub fn score(&self) -> u32 {
        self.score_f as u32
    }

    /// Starts at 1 + rank and grows by one for every 25 shells of the run.
    pub fn multiplier(&self) -> u32 {
        1 + self.rank + (self.shells / 25).min(5)
    }

    /// The multiplier, doubled while the pick-up lasts.
    pub fn points(&self) -> u32 {
        self.multiplier() * if self.double_t > 0.0 { 2 } else { 1 }
    }

    /// 0 at sunset, 1 in the middle of the night; returns to 0 at dawn.
    pub fn night(&self) -> f32 {
        let t = (self.dist / DAY_M).fract();
        (1.0 - (2.0 * t - 1.0).abs()).clamp(0.0, 1.0)
    }

    pub fn speed(&self) -> f32 {
        (SPEED0 + self.dist * 0.012).min(SPEED_MAX)
    }

    pub fn start(&mut self) {
        self.screen = Screen::Run;
        self.things.clear();
        self.dist = 0.0;
        self.lane = 0;
        self.x = 0.0;
        self.jump_t = 0.0;
        self.slide_t = 0.0;
        self.ramp_t = 0.0;
        self.magnet_t = 0.0;
        self.shield = false;
        self.double_t = 0.0;
        self.safe_t = 0.0;
        self.shells = 0;
        self.score_f = 0.0;
        self.jumps = 0;
        self.slides = 0;
        self.done = [false; 3];
        self.next_z = 30.0;
    }

    pub fn toggle_pause(&mut self) {
        self.screen = match self.screen {
            Screen::Run => Screen::Paused,
            Screen::Paused => Screen::Run,
            s => s,
        };
    }

    /// Lays rows ahead. A row never blocks all three lanes, and rows are far enough apart
    /// (in seconds at the current speed) to react and change lane twice.
    fn spawn(&mut self) {
        while self.next_z < self.dist + VIEW {
            let z = self.next_z;
            let free = self.rng.below(3) as i32 - 1;
            let ramp = z > 120.0 && self.rng.below(14) == 0;
            let power = !ramp && z > 60.0 && self.rng.below(11) == 0;
            if power {
                let kind = [Kind::Magnet, Kind::Shield, Kind::Double][self.rng.below(3) as usize];
                self.things.push(Thing {
                    z: z + 6.0,
                    lane: free,
                    kind,
                });
            }
            for lane in -1..=1 {
                if lane == free {
                    if ramp {
                        self.things.push(Thing {
                            z,
                            lane,
                            kind: Kind::Ramp,
                        });
                    } else {
                        for i in 0..4 {
                            let zz = z - 3.0 + i as f32 * 2.0;
                            self.things.push(Thing {
                                z: zz,
                                lane,
                                kind: Kind::Shell,
                            });
                        }
                    }
                } else if self.rng.below(10) < 7 {
                    let kind = match self.rng.below(3) {
                        0 => Kind::Barrier,
                        1 => Kind::Line,
                        _ => Kind::Van,
                    };
                    self.things.push(Thing { z, lane, kind });
                }
            }
            self.next_z += self.speed() * 0.95 + self.rng.below(6) as f32;
        }
    }

    fn progress(&self, m: Mission) -> u32 {
        match m.kind {
            0 => self.shells,
            1 => self.dist as u32,
            2 => self.score(),
            3 => self.jumps,
            _ => self.slides,
        }
    }

    pub fn update(&mut self, dt: f32, inp: &Input, enter: bool) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.05)
        } else {
            0.0
        };
        let left = inp.left && !self.prev.left;
        let right = inp.right && !self.prev.right;
        let up = inp.accel && !self.prev.accel;
        let down = inp.brake && !self.prev.brake;
        let go = (inp.turbo && !self.prev.turbo) || (enter && !self.prev_enter);
        self.prev = *inp;
        self.prev_enter = enter;
        self.anim += dt;
        match self.screen {
            Screen::Menu => {
                if left || right {
                    let unlocked: Vec<usize> =
                        (0..OUTFITS).filter(|&i| self.bank >= UNLOCK[i]).collect();
                    let at = unlocked.iter().position(|&i| i == self.outfit).unwrap_or(0);
                    let step = if right { 1 } else { unlocked.len() - 1 };
                    self.outfit = unlocked[(at + step) % unlocked.len()];
                    self.dirty = true;
                }
                if down {
                    self.tips = !self.tips;
                    self.dirty = true;
                }
                if go {
                    self.start();
                }
                return;
            }
            Screen::Paused => {
                if go {
                    self.screen = Screen::Run;
                }
                return;
            }
            Screen::Over => {
                self.over_t += dt;
                // a short delay so a key held at the crash does not skip the result
                if self.over_t > 0.6 && go {
                    self.start();
                } else if down {
                    self.screen = Screen::Menu;
                }
                return;
            }
            Screen::Run => {}
        }
        if left {
            self.lane = (self.lane - 1).max(-1);
        }
        if right {
            self.lane = (self.lane + 1).min(1);
        }
        if up && self.jump_t <= 0.0 && self.ramp_t <= 0.0 {
            self.jump_t = JUMP_T;
            self.slide_t = 0.0;
            self.jumps += 1;
        }
        if down && self.ramp_t <= 0.0 {
            // ducking in mid-air lands at once
            self.jump_t = 0.0;
            self.slide_t = SLIDE_T;
            self.slides += 1;
        }
        self.jump_t = (self.jump_t - dt).max(0.0);
        self.slide_t = (self.slide_t - dt).max(0.0);
        self.ramp_t = (self.ramp_t - dt).max(0.0);
        self.magnet_t = (self.magnet_t - dt).max(0.0);
        self.double_t = (self.double_t - dt).max(0.0);
        self.safe_t = (self.safe_t - dt).max(0.0);
        self.x += (self.lane as f32 * LANE_W - self.x) * (dt * 14.0).min(1.0);

        let old = self.dist;
        self.dist += self.speed() * dt;
        self.score_f += (self.dist - old) * self.points() as f32;
        self.spawn();

        // everything the courier passed during this step
        let (lane, now) = (self.lane, self.dist);
        let mut hit = false;
        let mut i = 0;
        while i < self.things.len() {
            let t = self.things[i];
            let pulled = self.magnet_t > 0.0 && t.kind == Kind::Shell;
            if (t.lane == lane || pulled) && t.z > old && t.z <= now {
                let high = self.ramp_t > 0.0;
                match t.kind {
                    Kind::Shell => {
                        self.shells += 1;
                        self.score_f += 2.0 * self.points() as f32;
                        self.things.swap_remove(i);
                        continue;
                    }
                    Kind::Ramp => self.ramp_t = RAMP_T,
                    Kind::Magnet | Kind::Shield | Kind::Double => {
                        match t.kind {
                            Kind::Magnet => self.magnet_t = POWER_T,
                            Kind::Double => self.double_t = POWER_T,
                            _ => self.shield = true,
                        }
                        self.things.swap_remove(i);
                        continue;
                    }
                    Kind::Barrier => hit |= !high && self.jump_t <= 0.0,
                    Kind::Line => hit |= !high && self.slide_t <= 0.0,
                    Kind::Van => hit |= !high,
                }
            }
            i += 1;
        }
        self.things.retain(|t| t.z > now - 6.0);

        for (k, m) in missions(self.rank).iter().enumerate() {
            if !self.done[k] && self.progress(*m) >= m.target {
                self.done[k] = true;
            }
        }
        if hit && self.safe_t <= 0.0 {
            if self.shield {
                self.shield = false;
                self.safe_t = 1.0;
            } else {
                self.finish();
            }
        }
    }

    fn finish(&mut self) {
        self.screen = Screen::Over;
        self.over_t = 0.0;
        self.best = self.best.max(self.score());
        let last = TOP_N - 1;
        self.top[last] = self.top[last].max(self.score());
        self.top.sort_unstable_by(|a, b| b.cmp(a));
        self.bank = self.bank.saturating_add(self.shells);
        // the new round starts with the next run
        if self.done.iter().all(|&d| d) && self.rank < MAX_RANK {
            self.rank += 1;
        }
        self.dirty = true;
    }

    pub fn render(&self, fb: &mut [u32]) {
        draw::scene(self, fb);
        draw::hud(self, fb);
    }
}

/// Two couriers on the same street, side by side. Same seed, so the same obstacles.
pub struct Duel {
    pub p: [Faleza; 2],
    buf: Vec<u32>,
    seed: u64,
}

impl Duel {
    pub fn new(seed: u64) -> Duel {
        let mut d = Duel {
            p: [Faleza::new(seed, None), Faleza::new(seed, None)],
            buf: vec![0; W * H],
            seed,
        };
        d.p[1].outfit = 1;
        for p in &mut d.p {
            p.tips = false;
            p.screen = Screen::Menu;
        }
        d
    }

    pub fn over(&self) -> bool {
        self.p.iter().all(|p| p.screen == Screen::Over)
    }

    pub fn running(&self) -> bool {
        self.p.iter().any(|p| p.screen == Screen::Run)
    }

    pub fn paused(&self) -> bool {
        self.p.iter().any(|p| p.screen == Screen::Paused)
    }

    pub fn toggle_pause(&mut self) {
        for p in &mut self.p {
            p.toggle_pause();
        }
    }

    /// Enter (or either turbo key) starts and restarts both runs together.
    pub fn update(&mut self, dt: f32, inp: &[Input; 2], enter: bool) {
        let go = enter || inp[0].turbo || inp[1].turbo;
        let waiting = self.p.iter().all(|p| p.screen == Screen::Menu);
        let again = self.over() && self.p.iter().all(|p| p.over_t > 0.6);
        if go && (waiting || again) {
            let outfit = self.p[1].outfit;
            self.seed += u64::from(again);
            *self = Duel::new(self.seed);
            self.p[1].outfit = outfit;
            for p in &mut self.p {
                p.start();
            }
            return;
        }
        if self.paused() {
            if go {
                self.toggle_pause();
            }
            return;
        }
        for (p, i) in self.p.iter_mut().zip(inp) {
            if p.screen == Screen::Run {
                p.update(dt, i, false);
            } else if p.screen == Screen::Over {
                p.over_t += dt.clamp(0.0, 0.05);
            }
        }
    }

    /// Each half shows the middle of that player's own picture.
    pub fn render(&mut self, fb: &mut [u32]) {
        for (n, p) in self.p.iter().enumerate() {
            draw::scene(p, &mut self.buf);
            draw::duel_hud(p, n, &mut self.buf);
            for y in 0..H {
                let from = y * W + W / 4;
                let to = y * W + n * W / 2;
                fb[to..to + W / 2].copy_from_slice(&self.buf[from..from + W / 2]);
            }
        }
        for y in 0..H {
            fb[y * W + W / 2 - 1..y * W + W / 2 + 1].fill(0xffffff);
        }
    }
}

fn li() -> usize {
    match lang() {
        Lang::En => 0,
        Lang::Ro => 1,
        Lang::Fr => 2,
        Lang::It => 3,
        Lang::Es => 4,
        Lang::Pt => 5,
        Lang::De => 6,
        Lang::Hu => 7,
    }
}

/// Texts in the order en, ro, fr, it, es, pt, de, hu.
pub const TEXTS: [[&str; 8]; 16] = [
    [
        "FALEZA", "FALEZA", "FALEZA", "FALEZA", "FALEZA", "FALEZA", "FALEZA", "FALEZA",
    ],
    [
        "SPACE: RUN",
        "SPACE: PORNEȘTE",
        "ESPACE: PARTIR",
        "SPAZIO: VIA",
        "ESPACIO: CORRER",
        "ESPAÇO: CORRER",
        "LEERTASTE: LOS",
        "SZÓKÖZ: RAJT",
    ],
    [
        "← → LANE  ↑ JUMP  ↓ DUCK",
        "← → BANDĂ  ↑ SALT  ↓ APLECARE",
        "← → VOIE  ↑ SAUT  ↓ BAISSER",
        "← → CORSIA  ↑ SALTO  ↓ GIÙ",
        "← → CARRIL  ↑ SALTO  ↓ AGACHAR",
        "← → FAIXA  ↑ SALTO  ↓ BAIXAR",
        "← → SPUR  ↑ SPRUNG  ↓ DUCKEN",
        "← → SÁV  ↑ UGRÁS  ↓ BEHÚZ",
    ],
    [
        "ROUND", "RUNDA", "TOURNÉE", "GIRO", "RONDA", "RONDA", "RUNDE", "KÖR",
    ],
    [
        "SHELLS",
        "SCOICI",
        "COQUILLAGES",
        "CONCHIGLIE",
        "CONCHAS",
        "CONCHAS",
        "MUSCHELN",
        "KAGYLÓ",
    ],
    [
        "METRES", "METRI", "MÈTRES", "METRI", "METROS", "METROS", "METER", "MÉTER",
    ],
    [
        "POINTS", "PUNCTE", "POINTS", "PUNTI", "PUNTOS", "PONTOS", "PUNKTE", "PONT",
    ],
    [
        "JUMPS", "SALTURI", "SAUTS", "SALTI", "SALTOS", "SALTOS", "SPRÜNGE", "UGRÁS",
    ],
    [
        "DUCKS",
        "APLECĂRI",
        "ESQUIVES",
        "SCHIVATE",
        "AGACHADAS",
        "AGACHAMENTOS",
        "DUCKER",
        "BEHÚZÁS",
    ],
    [
        "OUTFIT", "ȚINUTA", "TENUE", "TENUTA", "TRAJE", "TRAJE", "OUTFIT", "RUHA",
    ],
    [
        "BEST", "RECORD", "RECORD", "RECORD", "RÉCORD", "RECORDE", "BESTWERT", "REKORD",
    ],
    [
        "RUN OVER",
        "CURSĂ ÎNCHEIATĂ",
        "COURSE FINIE",
        "CORSA FINITA",
        "FIN DE CARRERA",
        "FIM DA CORRIDA",
        "LAUF VORBEI",
        "VÉGE",
    ],
    [
        "SPACE: AGAIN  ↓ MENU",
        "SPACE: DIN NOU  ↓ MENIU",
        "ESPACE: REJOUER  ↓ MENU",
        "SPAZIO: ANCORA  ↓ MENU",
        "ESPACIO: OTRA  ↓ MENÚ",
        "ESPAÇO: DE NOVO  ↓ MENU",
        "LEERTASTE: NOCHMAL  ↓ MENÜ",
        "SZÓKÖZ: ÚJRA  ↓ MENÜ",
    ],
    [
        "PAUSE", "PAUZĂ", "PAUSE", "PAUSA", "PAUSA", "PAUSA", "PAUSE", "SZÜNET",
    ],
    [
        "↓ TIPS",
        "↓ SFATURI",
        "↓ ASTUCES",
        "↓ CONSIGLI",
        "↓ CONSEJOS",
        "↓ DICAS",
        "↓ TIPPS",
        "↓ TIPPEK",
    ],
    [
        "JUMP BARRIERS, DUCK UNDER LINES",
        "SARI BARIERELE, TRECI SUB RUFE",
        "SAUTEZ LES BARRIÈRES, BAISSEZ-VOUS",
        "SALTA LE BARRIERE, ABBASSATI",
        "SALTA VALLAS, AGÁCHATE",
        "SALTE BARREIRAS, ABAIXE-SE",
        "SPRINGEN UND DUCKEN",
        "UGORD ÁT, BÚJJ ÁT",
    ],
];

fn tx(i: usize) -> &'static str {
    TEXTS[i][li()]
}

mod draw {
    use super::*;

    const HOR: f32 = 150.0;
    const CAM_D: f32 = 6.0;
    const CAM_H: f32 = 3.2;
    const F: f32 = 330.0;

    /// Scene supersampling: drawn at twice the size, then averaged down (antialiasing).
    const SS: f32 = 2.0;
    const SW: usize = W * 2;
    const SH: usize = H * 2;

    fn mix(a: u32, b: u32, t: f32) -> u32 {
        let t = t.clamp(0.0, 1.0);
        let c = |s: u32| {
            let x = ((a >> s) & 255) as f32;
            let y = ((b >> s) & 255) as f32;
            ((x + (y - x) * t) as u32) << s
        };
        c(16) | c(8) | c(0)
    }

    fn rect(fb: &mut [u32], x: f32, y: f32, w: f32, h: f32, c: u32) {
        let x0 = x.round().clamp(0.0, W as f32) as usize;
        let x1 = (x + w).round().clamp(0.0, W as f32) as usize;
        let y0 = y.round().clamp(0.0, H as f32) as usize;
        let y1 = (y + h).round().clamp(0.0, H as f32) as usize;
        for row in y0..y1 {
            fb[row * W + x0..row * W + x1.max(x0)].fill(c);
        }
    }

    /// The large drawing surface; all coordinates are given in screen (640x400) units.
    struct Canvas {
        px: Vec<u32>,
    }

    impl Canvas {
        fn span(&mut self, row: usize, x0: f32, x1: f32, c: u32, a: f32) {
            let x0 = (x0 * SS).round().clamp(0.0, SW as f32) as usize;
            let x1 = (x1 * SS).round().clamp(0.0, SW as f32) as usize;
            let line = &mut self.px[row * SW + x0..row * SW + x1.max(x0)];
            if a >= 1.0 {
                line.fill(c);
            } else {
                for p in line {
                    *p = mix(*p, c, a);
                }
            }
        }

        fn rows(y0: f32, y1: f32) -> std::ops::Range<usize> {
            let a = (y0 * SS).round().clamp(0.0, SH as f32) as usize;
            let b = (y1 * SS).round().clamp(0.0, SH as f32) as usize;
            a..b.max(a)
        }

        fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32) {
            for row in Self::rows(y, y + h) {
                self.span(row, x, x + w, c, 1.0);
            }
        }

        fn shade(&mut self, x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32) {
            for row in Self::rows(y, y + h) {
                let t = (row as f32 / SS - y) / h.max(0.001);
                self.span(row, x, x + w, mix(top, bottom, t), 1.0);
            }
        }

        /// Filled convex polygon.
        fn poly(&mut self, p: &[(f32, f32)], c: u32, a: f32) {
            let lo = p.iter().map(|v| v.1).fold(f32::MAX, f32::min);
            let hi = p.iter().map(|v| v.1).fold(f32::MIN, f32::max);
            for row in Self::rows(lo, hi) {
                let y = (row as f32 + 0.5) / SS;
                let (mut l, mut r) = (f32::MAX, f32::MIN);
                for i in 0..p.len() {
                    let (a0, b0) = (p[i], p[(i + 1) % p.len()]);
                    if (a0.1 <= y) != (b0.1 <= y) {
                        let x = a0.0 + (b0.0 - a0.0) * (y - a0.1) / (b0.1 - a0.1);
                        l = l.min(x);
                        r = r.max(x);
                    }
                }
                if l < r {
                    self.span(row, l, r, c, a);
                }
            }
        }

        fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u32, a: f32) {
            for row in Self::rows(cy - ry, cy + ry) {
                let d = ((row as f32 + 0.5) / SS - cy) / ry.max(0.001);
                let w = rx * (1.0 - d * d).max(0.0).sqrt();
                self.span(row, cx - w, cx + w, c, a);
            }
        }

        fn disc(&mut self, cx: f32, cy: f32, r: f32, c: u32) {
            self.ellipse(cx, cy, r, r, c, 1.0);
        }

        /// Soft additive light.
        fn glow(&mut self, cx: f32, cy: f32, r: f32, c: u32, strength: f32) {
            if r < 0.5 {
                return;
            }
            let x0 = ((cx - r) * SS).clamp(0.0, SW as f32) as usize;
            let x1 = ((cx + r) * SS).clamp(0.0, SW as f32) as usize;
            for row in Self::rows(cy - r, cy + r) {
                for x in x0..x1 {
                    let (dx, dy) = (x as f32 / SS - cx, row as f32 / SS - cy);
                    let k = 1.0 - (dx * dx + dy * dy) / (r * r);
                    if k <= 0.0 {
                        continue;
                    }
                    let k = k * k * strength;
                    let p = &mut self.px[row * SW + x];
                    let add = |s: u32| {
                        let v = ((*p >> s) & 255) as f32 + ((c >> s) & 255) as f32 * k;
                        (v.min(255.0) as u32) << s
                    };
                    *p = add(16) | add(8) | add(0);
                }
            }
        }

        fn downsample(&self, fb: &mut [u32]) {
            for y in 0..H {
                let top = &self.px[2 * y * SW..(2 * y + 1) * SW];
                let low = &self.px[(2 * y + 1) * SW..(2 * y + 2) * SW];
                for x in 0..W {
                    let q = [top[2 * x], top[2 * x + 1], low[2 * x], low[2 * x + 1]];
                    let rb: u32 = q.iter().map(|p| p & 0x00ff_00ff).sum();
                    let g: u32 = q.iter().map(|p| p & 0x0000_ff00).sum();
                    fb[y * W + x] = ((rb >> 2) & 0x00ff_00ff) | ((g >> 2) & 0x0000_ff00);
                }
            }
        }
    }

    /// Bright parts bleed light (quarter size), corners darken.
    fn finish(fb: &mut [u32]) {
        const BW: usize = W / 4;
        const BH: usize = H / 4;
        let mut b = vec![[0i32; 3]; BW * BH];
        for by in 0..BH {
            for bx in 0..BW {
                let p = fb[(by * 4 + 2) * W + bx * 4 + 2];
                let c = [
                    (p >> 16) as i32 & 255,
                    (p >> 8) as i32 & 255,
                    p as i32 & 255,
                ];
                let l = (c[0] * 3 + c[1] * 6 + c[2]) / 10;
                let k = (l - 185).max(0);
                b[by * BW + bx] = c.map(|v| v * k / 70);
            }
        }
        let mut t = b.clone();
        for _ in 0..2 {
            for (dx, dy) in [(1usize, 0usize), (0, 1)] {
                for y in 0..BH {
                    for x in 0..BW {
                        let mut acc = [0i32; 3];
                        for d in 0..7usize {
                            let sx = (x + d * dx).saturating_sub(3 * dx).min(BW - 1);
                            let sy = (y + d * dy).saturating_sub(3 * dy).min(BH - 1);
                            for i in 0..3 {
                                acc[i] += b[sy * BW + sx][i];
                            }
                        }
                        t[y * BW + x] = acc.map(|v| v / 7);
                    }
                }
                std::mem::swap(&mut b, &mut t);
            }
        }
        for y in 0..H {
            let vy = (y as f32 / H as f32 - 0.5) * 2.0;
            for x in 0..W {
                let vx = (x as f32 / W as f32 - 0.5) * 2.0;
                let v = 1.0 - 0.14 * (vx * vx * vy * vy + 0.5 * (vx * vx + vy * vy));
                let g = b[(y / 4) * BW + x / 4];
                let p = fb[y * W + x];
                let f = |s: u32, i: usize| {
                    let c = (p >> s) as i32 & 255;
                    // screen blend keeps highlights from clipping
                    let c = c + (255 - c) * g[i].min(255) / 320;
                    ((c as f32 * v) as u32).min(255) << s
                };
                fb[y * W + x] = f(16, 0) | f(8, 1) | f(0, 2);
            }
        }
    }

    /// Screen position and pixels per metre of a point `z` metres ahead of the courier.
    fn project(x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let s = F / (z + CAM_D).max(1.0);
        (W as f32 / 2.0 + x * s, HOR + (CAM_H - y) * s, s)
    }

    fn pt(x: f32, y: f32, z: f32) -> (f32, f32) {
        let p = project(x, y, z.max(-CAM_D + 1.2));
        (p.0, p.1)
    }

    fn sky(f: &Faleza, cv: &mut Canvas) {
        let night = f.night();
        for row in 0..(HOR * SS) as usize {
            let t = row as f32 / (HOR * SS);
            let c = if t < 0.55 {
                mix(0x241b57, 0xc2527a, t / 0.55)
            } else {
                mix(0xc2527a, 0xffc07a, (t - 0.55) / 0.45)
            };
            cv.span(row, 0.0, W as f32, mix(c, 0x070a1f, night * 0.85), 1.0);
        }
        if night > 0.35 {
            for i in 0..120u32 {
                let h = i.wrapping_mul(2_654_435_761);
                let (sx, sy) = ((h >> 8) % W as u32, (h >> 20) % (HOR as u32 - 20));
                let tw = 0.6 + 0.4 * (f.anim * 2.0 + i as f32).sin();
                cv.ellipse(
                    sx as f32,
                    sy as f32,
                    0.8,
                    0.8,
                    0xffffff,
                    (night - 0.35) * 1.5 * tw,
                );
            }
        }
        // the sun sets, the moon takes its place
        let sun = if night < 0.5 { 0xffe2a8 } else { 0xdfe8ff };
        let sy = 122.0 - 60.0 * night;
        cv.glow(430.0, sy, 110.0, sun, 0.45 * (1.0 - 0.6 * night));
        cv.disc(430.0, sy, 26.0 - 8.0 * night, sun);
        // long evening clouds drifting slowly
        for i in 0..9 {
            let fi = i as f32;
            let x = (fi * 167.0 + f.anim * (3.0 + fi % 3.0)).rem_euclid(W as f32 + 200.0) - 100.0;
            let y = 24.0 + (fi * 37.0) % 92.0;
            let c = mix(0xff9f8f, 0x39305e, night);
            for k in 0..4 {
                let k = k as f32;
                cv.ellipse(
                    x + k * 19.0,
                    y + (k % 2.0) * 3.0,
                    34.0 - k * 4.0,
                    5.0,
                    c,
                    0.33,
                );
            }
        }
        // headland with a lighthouse on the horizon
        let hill = mix(0x6b3f6e, 0x0d0f26, night);
        cv.poly(
            &[
                (330.0, HOR),
                (395.0, HOR - 11.0),
                (445.0, HOR - 6.0),
                (500.0, HOR),
            ],
            hill,
            0.9,
        );
        cv.poly(
            &[
                (500.0, HOR),
                (586.0, HOR - 20.0),
                (660.0, HOR - 12.0),
                (660.0, HOR),
            ],
            hill,
            1.0,
        );
        cv.rect(584.0, HOR - 40.0, 5.0, 22.0, mix(0xf4e1d2, 0x8a86a8, night));
        cv.rect(583.0, HOR - 44.0, 7.0, 5.0, 0x2c2440);
        if (f.anim * 0.5).fract() < 0.4 {
            cv.glow(586.5, HOR - 41.0, 16.0, 0xfff0b0, 0.9);
        }
    }

    fn ground(f: &Faleza, cv: &mut Canvas) {
        let night = f.night();
        let dark = |c: u32| mix(c, 0x0b0d22, night * 0.6);
        for row in (HOR * SS) as usize..SH {
            let y = (row as f32 + 0.5) / SS;
            let d = (y - HOR) / (H as f32 - HOR);
            let z = CAM_H * F / (y - HOR) - CAM_D;
            let s = F / (z + CAM_D);
            let cx = W as f32 / 2.0;
            let half = 1.6 * LANE_W * s;
            let wz = z + f.dist;
            // pavement tiles on the left, moving water on the right
            let tile = (wz / 1.5).rem_euclid(2.0) < 1.0;
            let pave = mix(0xd69a7c, 0x7d5058, d);
            cv.span(
                row,
                0.0,
                cx,
                dark(if tile {
                    pave
                } else {
                    mix(pave, 0x000000, 0.06)
                }),
                1.0,
            );
            let swell = (wz * 0.9 + f.anim * 1.7).sin() * 0.04 + (wz * 0.23 - f.anim).sin() * 0.05;
            let sea = mix(0xd9829a, 0x17446e, d * 1.7);
            cv.span(
                row,
                cx,
                W as f32,
                dark(mix(sea, 0xffffff, swell * (1.0 - d))),
                1.0,
            );
            // sun (or moon) trail on the water
            for k in 0..3 {
                let k = k as f32;
                let wob = (y * (0.21 + 0.07 * k) + f.anim * (2.0 + k)).sin();
                let w = (3.0 + 34.0 * d)
                    * (0.35 + 0.65 * (y * 0.9 + k * 2.0 + f.anim * 4.0).sin().abs());
                let x = 430.0 + wob * (6.0 + 30.0 * d) + (k - 1.0) * 16.0 * d;
                let c = if night < 0.5 { 0xffd9a0 } else { 0xcfe0ff };
                cv.span(row, x - w / 2.0, x + w / 2.0, c, 0.28 * (1.0 - 0.5 * d));
            }
            // sea wall and road
            cv.span(
                row,
                cx + half + 0.5 * s,
                cx + half + 0.95 * s,
                dark(0x9b6a6a),
                1.0,
            );
            let kerb = if (wz / 3.0).rem_euclid(2.0) < 1.0 {
                0xf3d9c0
            } else {
                0xc9745f
            };
            cv.span(row, cx - half - 0.5 * s, cx - half, dark(kerb), 1.0);
            cv.span(row, cx + half, cx + half + 0.5 * s, dark(kerb), 1.0);
            let grain = if (wz * 2.3).rem_euclid(2.0) < 1.0 {
                0x4a4258
            } else {
                0x474055
            };
            cv.span(
                row,
                cx - half,
                cx + half,
                dark(mix(mix(0x8d6a86, grain, 0.35 + d), grain, d)),
                1.0,
            );
            if (wz / 3.0).rem_euclid(2.0) < 1.0 {
                for l in [-0.5f32, 0.5] {
                    let x = cx + l * LANE_W * s;
                    cv.span(row, x - 0.035 * s, x + 0.035 * s, dark(0xf6e7cf), 1.0);
                }
            }
        }
    }

    /// Houses with awnings on the left, palms and lamps on the sea wall, boats on the water.
    fn roadside(f: &Faleza, cv: &mut Canvas) {
        const WALLS: [u32; 5] = [0xf2b880, 0x8fc1b5, 0xe98a7b, 0xf6e0a4, 0xb59ac9];
        let night = f.night();
        for i in (0..16).rev() {
            let k = (f.dist / 9.0) as usize + i;
            let z = k as f32 * 9.0 - f.dist;
            if z < -3.0 {
                continue;
            }
            let h = 5.0 + ((k * 7) % 4) as f32;
            let haze = (z / VIEW).clamp(0.0, 1.0) * 0.75;
            let tone = |c: u32| {
                mix(
                    mix(c, 0x0b0d22, night * 0.55),
                    mix(0xe89a86, 0x151a38, night),
                    haze,
                )
            };
            let wall = WALLS[k % WALLS.len()];
            let (near, far, x) = (z, z + 8.2, -4.6f32);
            // side wall facing the road, in perspective
            cv.poly(
                &[
                    pt(x, 0.0, near),
                    pt(x, h, near),
                    pt(x, h, far),
                    pt(x, 0.0, far),
                ],
                tone(mix(wall, 0x3a2350, 0.28)),
                1.0,
            );
            // front face
            let (fx, fy, s) = project(x, 0.0, near);
            let w = 4.0 * s;
            cv.shade(
                fx - w,
                fy - h * s,
                w,
                h * s,
                tone(mix(wall, 0xffe0c0, 0.2)),
                tone(mix(wall, 0x5a3050, 0.18)),
            );
            cv.poly(
                &[
                    (fx - w - 0.2 * s, fy - h * s),
                    (fx - w / 2.0, fy - (h + 1.1) * s),
                    (fx + 0.2 * s, fy - h * s),
                ],
                tone(0x9c4f4a),
                1.0,
            );
            let window = |cv: &mut Canvas, lit: bool, q: [(f32, f32); 4]| {
                let c = if lit { 0xffd98a } else { tone(0x4c3f66) };
                cv.poly(&q, c, 1.0);
                if lit && night > 0.2 {
                    cv.glow(q[0].0, q[0].1, 0.9 * s, 0xffb860, 0.35 * night);
                }
            };
            for floor in 0..3 {
                let top = h - 0.8 - floor as f32 * 1.6;
                if top < 2.6 {
                    break;
                }
                for col in 0..3 {
                    let wx = fx - w + (0.4 + col as f32 * 1.2) * s;
                    let wy = fy - top * s;
                    let lit = (k + col + floor).is_multiple_of(3);
                    cv.rect(
                        wx - 0.07 * s,
                        wy - 0.07 * s,
                        0.74 * s,
                        1.04 * s,
                        tone(0xfff0dc),
                    );
                    window(
                        cv,
                        lit,
                        [
                            (wx, wy),
                            (wx + 0.6 * s, wy),
                            (wx + 0.6 * s, wy + 0.9 * s),
                            (wx, wy + 0.9 * s),
                        ],
                    );
                    // the same floor on the side wall
                    let za = near + 0.9 + col as f32 * 2.4;
                    let lit = (k + col * 2 + floor).is_multiple_of(4);
                    window(
                        cv,
                        lit,
                        [
                            pt(x, top, za),
                            pt(x, top, za + 1.2),
                            pt(x, top - 0.9, za + 1.2),
                            pt(x, top - 0.9, za),
                        ],
                    );
                }
            }
            let awn = if k.is_multiple_of(2) {
                0x2f8f89
            } else {
                0xc8453c
            };
            for stripe in 0..6 {
                let a = near + 0.6 + stripe as f32 * 1.1;
                let c = if stripe % 2 == 0 { awn } else { 0xf6ead8 };
                cv.poly(
                    &[
                        pt(x, 2.4, a),
                        pt(x, 2.4, a + 1.1),
                        pt(x + 1.0, 1.9, a + 1.1),
                        pt(x + 1.0, 1.9, a),
                    ],
                    tone(c),
                    1.0,
                );
            }
            // palm or lamp on the sea side
            let (px, py, s) = project(3.2, 0.0, z + 4.0);
            cv.ellipse(px - 0.8 * s, py, 1.1 * s, 0.18 * s, 0x1a1030, 0.3);
            if k.is_multiple_of(2) {
                let sway = (f.anim * 1.3 + k as f32).sin() * 0.08 * s;
                cv.poly(
                    &[
                        (px - 0.14 * s, py),
                        (px + 0.14 * s, py),
                        (px + sway + 0.07 * s, py - 4.0 * s),
                        (px + sway - 0.07 * s, py - 4.0 * s),
                    ],
                    tone(0x6b4434),
                    1.0,
                );
                let (tx, ty) = (px + sway, py - 4.0 * s);
                for (dx, dy) in [
                    (-1.6f32, 0.5f32),
                    (-1.2, -0.5),
                    (-0.2, -0.95),
                    (0.9, -0.75),
                    (1.55, 0.25),
                ] {
                    let mid = (tx + dx * 0.55 * s, ty + (dy * 0.6 - 0.35) * s);
                    let tip = (tx + dx * s, ty + dy * s);
                    cv.poly(
                        &[(tx, ty), mid, tip, (mid.0, mid.1 + 0.42 * s)],
                        tone(mix(0x2e6b4f, 0x7fae5a, -dy * 0.6)),
                        1.0,
                    );
                }
                cv.disc(tx, ty + 0.1 * s, 0.22 * s, tone(0x8a5a2c));
            } else {
                cv.rect(
                    px - 0.06 * s,
                    py - 3.0 * s,
                    0.12 * s,
                    3.0 * s,
                    tone(0x2c2440),
                );
                cv.glow(
                    px,
                    py - 3.05 * s,
                    (0.9 + 1.2 * night) * s,
                    0xffd070,
                    0.35 + 0.45 * night,
                );
                cv.disc(px, py - 3.05 * s, 0.2 * s, 0xfff4cc);
                if night > 0.2 {
                    cv.glow(px - 1.6 * s, py, 1.6 * s, 0xffb860, 0.25 * night);
                }
            }
            if k.is_multiple_of(5) {
                let bob = (f.anim * 1.5 + k as f32).sin() * 0.12;
                let (bx, by, s) = project(12.0, bob, z + 8.0);
                cv.poly(
                    &[
                        (bx - 1.4 * s, by - 0.35 * s),
                        (bx + 1.6 * s, by - 0.35 * s),
                        (bx + 1.1 * s, by + 0.1 * s),
                        (bx - 1.0 * s, by + 0.1 * s),
                    ],
                    tone(0x3b2a4a),
                    1.0,
                );
                cv.rect(
                    bx - 0.04 * s,
                    by - 3.2 * s,
                    0.08 * s,
                    2.9 * s,
                    tone(0x2c2440),
                );
                cv.poly(
                    &[
                        (bx + 0.08 * s, by - 3.1 * s),
                        (bx + 1.5 * s, by - 0.55 * s),
                        (bx + 0.08 * s, by - 0.55 * s),
                    ],
                    tone(0xfff1de),
                    1.0,
                );
                cv.poly(
                    &[
                        (bx - 0.08 * s, by - 2.6 * s),
                        (bx - 0.08 * s, by - 0.55 * s),
                        (bx - 1.0 * s, by - 0.55 * s),
                    ],
                    tone(0xf0b9a0),
                    1.0,
                );
                cv.ellipse(bx, by + 0.3 * s, 1.5 * s, 0.14 * s, 0xffffff, 0.2);
            }
        }
    }

    fn thing(f: &Faleza, cv: &mut Canvas, t: &Thing) {
        let z = t.z - f.dist;
        if !(-4.0..VIEW).contains(&z) {
            return;
        }
        let lx = t.lane as f32 * LANE_W;
        let (x, y, s) = project(lx, 0.0, z);
        if t.kind != Kind::Shell {
            cv.ellipse(x, y, 0.55 * s, 0.12 * s, 0x120a20, 0.45);
        }
        match t.kind {
            Kind::Shell => {
                let cy = y - 0.6 * s - (f.anim * 3.0 + t.z).sin() * 0.05 * s;
                cv.ellipse(x, y, 0.18 * s, 0.05 * s, 0x120a20, 0.3);
                cv.glow(x, cy, 0.45 * s, 0xff9fb0, 0.45);
                // a fan of ribs over a small hinge
                for i in 0..7 {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 7.0);
                    let b = a + std::f32::consts::PI / 7.0;
                    let r = 0.22 * s;
                    let c = if i % 2 == 0 { 0xfff0ea } else { 0xf6b8b4 };
                    cv.poly(
                        &[
                            (x, cy + 0.12 * s),
                            (x + a.cos() * r, cy + a.sin() * r),
                            (x + b.cos() * r, cy + b.sin() * r),
                        ],
                        c,
                        1.0,
                    );
                }
                cv.rect(x - 0.07 * s, cy + 0.09 * s, 0.14 * s, 0.07 * s, 0xe78a9a);
            }
            Kind::Barrier => {
                for side in [-0.34, 0.26] {
                    cv.rect(x + side * s, y - 0.34 * s, 0.08 * s, 0.34 * s, 0x2c2440);
                }
                cv.shade(
                    x - 0.44 * s,
                    y - 0.58 * s,
                    0.88 * s,
                    0.32 * s,
                    0xffffff,
                    0xc9c2c8,
                );
                for i in 0..3 {
                    let a = x + (-0.40 + i as f32 * 0.3) * s;
                    cv.poly(
                        &[
                            (a + 0.08 * s, y - 0.58 * s),
                            (a + 0.22 * s, y - 0.58 * s),
                            (a + 0.14 * s, y - 0.26 * s),
                            (a, y - 0.26 * s),
                        ],
                        0x2f6fd0,
                        1.0,
                    );
                }
                let blink = (f.anim * 4.0).sin() > 0.0;
                cv.disc(
                    x,
                    y - 0.66 * s,
                    0.07 * s,
                    if blink { 0xffc23d } else { 0x8a6a20 },
                );
                if blink {
                    cv.glow(x, y - 0.66 * s, 0.4 * s, 0xffb020, 0.7);
                }
            }
            Kind::Line => {
                for side in [-0.5, 0.45] {
                    cv.shade(
                        x + side * s,
                        y - 2.15 * s,
                        0.06 * s,
                        2.15 * s,
                        0x8a6250,
                        0x3f2a22,
                    );
                }
                cv.rect(x - 0.5 * s, y - 2.12 * s, s, 0.04 * s, 0x2c2440);
                for (i, c) in [0xffffff, 0x58b4d1, 0xef6f6c].iter().enumerate() {
                    let a = x + (-0.42 + i as f32 * 0.3) * s;
                    let w = (f.anim * 3.0 + i as f32 + t.z).sin() * 0.05 * s;
                    cv.poly(
                        &[
                            (a, y - 2.1 * s),
                            (a + 0.25 * s, y - 2.1 * s),
                            (a + 0.25 * s + w, y - 1.0 * s),
                            (a + w, y - 0.98 * s),
                        ],
                        *c,
                        1.0,
                    );
                    cv.poly(
                        &[
                            (a, y - 2.1 * s),
                            (a + 0.08 * s, y - 2.1 * s),
                            (a + 0.08 * s + w, y - 0.99 * s),
                            (a + w, y - 0.98 * s),
                        ],
                        0x2c2440,
                        0.16,
                    );
                }
            }
            Kind::Van => {
                // a box in perspective: roof, visible side and rear doors
                let (l, r, hi, len) = (lx - 0.45, lx + 0.45, 1.7, 1.8);
                cv.poly(
                    &[
                        pt(l, hi, z),
                        pt(r, hi, z),
                        pt(r, hi, z + len),
                        pt(l, hi, z + len),
                    ],
                    0x6fb39a,
                    1.0,
                );
                let edge = if t.lane <= 0 { r } else { l };
                if t.lane != 0 {
                    cv.poly(
                        &[
                            pt(edge, 0.2, z),
                            pt(edge, hi, z),
                            pt(edge, hi, z + len),
                            pt(edge, 0.2, z + len),
                        ],
                        0x2c5c4d,
                        1.0,
                    );
                }
                cv.shade(
                    x - 0.45 * s,
                    y - 1.7 * s,
                    0.9 * s,
                    1.5 * s,
                    0x55a086,
                    0x2f6656,
                );
                cv.shade(
                    x - 0.36 * s,
                    y - 1.55 * s,
                    0.72 * s,
                    0.5 * s,
                    0xe8fbff,
                    0x6f9fb4,
                );
                cv.rect(x - 0.008 * s, y - 1.0 * s, 0.016 * s, 0.72 * s, 0x24483d);
                for side in [-0.4, 0.26] {
                    cv.rect(x + side * s, y - 0.62 * s, 0.14 * s, 0.16 * s, 0xff4d4d);
                    cv.glow(
                        x + (side + 0.07) * s,
                        y - 0.54 * s,
                        0.35 * s,
                        0xff2020,
                        0.35 + 0.4 * f.night(),
                    );
                }
                for side in [-0.45, 0.25] {
                    cv.rect(x + side * s, y - 0.24 * s, 0.2 * s, 0.24 * s, 0x1b1725);
                }
            }
            Kind::Magnet | Kind::Shield | Kind::Double => {
                let (c, l) = match t.kind {
                    Kind::Magnet => (0xe0455a, "M"),
                    Kind::Shield => (0x3fa7ff, "S"),
                    _ => (0xffc83d, "X2"),
                };
                let r = 0.3 * s;
                let cy = y - 0.8 * s - (f.anim * 3.0).sin() * 0.08 * s;
                cv.glow(x, cy, 2.4 * r, c, 0.7);
                cv.disc(x, cy, r, 0xffffff);
                cv.disc(x, cy, r * 0.84, c);
                cv.ellipse(
                    x - 0.25 * r,
                    cy - 0.45 * r,
                    0.4 * r,
                    0.22 * r,
                    0xffffff,
                    0.55,
                );
                let k = r / 6.0;
                if k >= 0.5 {
                    let chars = l.chars().count() as f32;
                    let x0 = x - (chars * 4.0 - 1.0) * k / 2.0;
                    for (n, ch) in l.chars().enumerate() {
                        if let Some(g) = font::glyph(ch) {
                            for (i, b) in g.bytes().enumerate() {
                                if b == b'#' {
                                    cv.rect(
                                        x0 + (n * 4 + i % 3) as f32 * k,
                                        cy + ((i / 3) as f32 - 2.5) * k,
                                        k,
                                        k,
                                        0xffffff,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            Kind::Ramp => {
                cv.poly(
                    &[
                        pt(lx - 0.45, 0.0, z - 1.0),
                        pt(lx + 0.45, 0.0, z - 1.0),
                        pt(lx + 0.35, 0.8, z + 1.0),
                        pt(lx - 0.35, 0.8, z + 1.0),
                    ],
                    0xd9823a,
                    1.0,
                );
                for i in 0..3 {
                    let u = 0.2 + i as f32 * 0.25;
                    let (za, hy) = (z - 1.0 + 2.0 * u, 0.8 * u);
                    cv.poly(
                        &[
                            pt(lx - 0.25, hy, za),
                            pt(lx, hy + 0.12, za + 0.3),
                            pt(lx + 0.25, hy, za),
                            pt(lx, hy + 0.04, za + 0.1),
                        ],
                        0xfff1c0,
                        1.0,
                    );
                }
            }
        }
    }

    /// The courier on an electric kick scooter, seen from behind.
    fn courier(f: &Faleza, cv: &mut Canvas) {
        let (jacket, helmet) = COLORS[f.outfit.min(OUTFITS - 1)];
        let mut h = 0.0;
        if f.jump_t > 0.0 {
            h = (std::f32::consts::PI * (1.0 - f.jump_t / JUMP_T)).sin() * 1.1;
        }
        if f.ramp_t > 0.0 {
            h = 2.0 * (f.ramp_t.min(RAMP_T - f.ramp_t) * 4.0).clamp(0.0, 1.0);
        }
        let (x, ground, s) = project(f.x, 0.0, 0.0);
        let shrink = 1.0 - h * 0.2;
        cv.ellipse(
            x,
            ground,
            0.42 * s * shrink,
            0.1 * s * shrink,
            0x100818,
            0.5,
        );
        let y = ground - h * s;
        if f.screen == Screen::Over {
            cv.ellipse(x - 0.15 * s, y - 0.13 * s, 0.5 * s, 0.15 * s, jacket, 1.0);
            cv.disc(x + 0.45 * s, y - 0.18 * s, 0.17 * s, helmet);
            return;
        }
        let low = if f.slide_t > 0.0 { 0.55 } else { 1.0 };
        let run = f.screen == Screen::Run;
        let bob = if run {
            (f.anim * 14.0).sin() * 0.012 * s
        } else {
            0.0
        };
        let lean = (f.lane as f32 * LANE_W - f.x) * 0.18 * s;
        // headlight pool and speed streaks
        if f.night() > 0.2 {
            cv.glow(x, ground - 0.9 * s, 1.1 * s, 0xfff0c0, 0.2 * f.night());
        }
        if run && f.speed() > 24.0 {
            for i in 0..6 {
                let p = (f.anim * 3.0 + i as f32 / 6.0).fract();
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let lx = x + side * (0.5 + 0.1 * i as f32) * s;
                cv.rect(lx, ground - 1.4 * s + p * 1.3 * s, 1.0, 0.25 * s, 0xffe9d0);
            }
        }
        // wheel, deck and tail light
        cv.ellipse(x, y - 0.14 * s, 0.075 * s, 0.14 * s, 0x17131f, 1.0);
        cv.ellipse(x, y - 0.14 * s, 0.025 * s, 0.07 * s, 0x8d93a3, 1.0);
        cv.shade(
            x - 0.2 * s,
            y - 0.31 * s,
            0.4 * s,
            0.1 * s,
            0xeef2f8,
            0x7d8494,
        );
        cv.rect(x - 0.04 * s, y - 0.29 * s, 0.08 * s, 0.05 * s, 0xff4050);
        cv.glow(x, y - 0.26 * s, 0.3 * s, 0xff2030, 0.6);
        // legs and shoes
        let hip = y - (0.31 + 0.55 * low) * s + bob;
        for side in [-1.0f32, 1.0] {
            let foot = x + side * 0.1 * s;
            cv.poly(
                &[
                    (foot - 0.06 * s, y - 0.33 * s),
                    (foot + 0.06 * s, y - 0.33 * s),
                    (x + lean * 0.4 + side * 0.15 * s + 0.07 * s, hip),
                    (x + lean * 0.4 + side * 0.15 * s - 0.07 * s, hip),
                ],
                mix(0x2c3150, 0x555c80, 0.5 - side * 0.5),
                1.0,
            );
            cv.ellipse(foot, y - 0.33 * s, 0.085 * s, 0.045 * s, 0xf4f0e8, 1.0);
        }
        // jacket with shoulders, arms to the handlebar, parcel bag, helmet
        let cx = x + lean;
        let top = hip - 0.64 * low * s;
        let lit = mix(jacket, 0xffffff, 0.22);
        let dim = mix(jacket, 0x1a1030, 0.3);
        for side in [-1.0f32, 1.0] {
            cv.poly(
                &[
                    (cx + side * 0.25 * s, top + 0.08 * s),
                    (cx + side * 0.44 * s, top + 0.38 * low * s),
                    (cx + side * 0.34 * s, top + 0.44 * low * s),
                    (cx + side * 0.2 * s, top + 0.25 * low * s),
                ],
                dim,
                1.0,
            );
        }
        cv.poly(
            &[
                (cx - 0.28 * s, top + 0.1 * s),
                (cx - 0.18 * s, top),
                (cx, top),
                (cx, hip + 0.02 * s),
                (cx - 0.21 * s, hip + 0.02 * s),
            ],
            lit,
            1.0,
        );
        cv.poly(
            &[
                (cx, top),
                (cx + 0.18 * s, top),
                (cx + 0.28 * s, top + 0.1 * s),
                (cx + 0.21 * s, hip + 0.02 * s),
                (cx, hip + 0.02 * s),
            ],
            jacket,
            1.0,
        );
        cv.shade(
            cx - 0.2 * s,
            hip - 0.52 * low * s,
            0.4 * s,
            0.4 * low * s,
            0xb47d4c,
            0x6f4527,
        );
        cv.rect(
            cx - 0.2 * s,
            hip - 0.36 * low * s,
            0.4 * s,
            0.05 * s,
            0xf2d9a6,
        );
        let hy = top - 0.16 * s;
        cv.disc(cx, hy, 0.18 * s, helmet);
        cv.ellipse(cx, hy + 0.09 * s, 0.17 * s, 0.07 * s, 0x1a1030, 0.25);
        cv.ellipse(
            cx - 0.06 * s,
            hy - 0.08 * s,
            0.07 * s,
            0.04 * s,
            0xffffff,
            0.6,
        );
        if f.shield {
            let pulse = 0.14 + 0.05 * (f.anim * 6.0).sin();
            cv.ellipse(cx, y - 0.8 * s, 0.62 * s, 1.0 * s, 0x6fd0ff, pulse);
            cv.glow(cx, y - 0.8 * s, 1.2 * s, 0x2080ff, 0.3);
        }
        if f.magnet_t > 0.0 {
            cv.glow(cx, y - 0.8 * s, 1.1 * s, 0xff3050, 0.3);
        }
    }

    pub fn scene(f: &Faleza, fb: &mut [u32]) {
        thread_local! {
            static CANVAS: std::cell::RefCell<Canvas> = std::cell::RefCell::new(Canvas { px: vec![0; SW * SH] });
        }
        CANVAS.with_borrow_mut(|cv| {
            sky(f, cv);
            ground(f, cv);
            roadside(f, cv);
            // things, far to near
            let mut order: Vec<&Thing> = f.things.iter().collect();
            order.sort_by(|a, b| b.z.total_cmp(&a.z));
            let split = order.partition_point(|t| t.z - f.dist > 0.0);
            for t in &order[..split] {
                thing(f, cv, t);
            }
            courier(f, cv);
            for t in &order[split..] {
                thing(f, cv, t);
            }
            cv.downsample(fb);
        });
        finish(fb);
    }

    /// at their own size.
    fn glyphs(fb: &mut [u32], x: i32, y: i32, s: &str, scale: i32, c: u32) {
        let px = |fb: &mut [u32], gx: i32, gy: i32| {
            rect(fb, gx as f32, gy as f32, scale as f32, scale as f32, c);
        };
        for (n, ch) in s.chars().enumerate() {
            let cx = x + n as i32 * 4 * scale;
            if let Some(g) = font::glyph(ch) {
                if font::fold(ch).1 {
                    px(fb, cx + scale, y - scale);
                }
                for (i, b) in g.bytes().enumerate() {
                    if b == b'#' {
                        px(fb, cx + (i % 3) as i32 * scale, y + (i / 3) as i32 * scale);
                    }
                }
            }
        }
    }

    fn label(fb: &mut [u32], x: i32, y: i32, s: &str, scale: i32, c: u32) {
        glyphs(fb, x + 1, y + 1, s, scale, 0x140f22);
        glyphs(fb, x, y, s, scale, c);
    }

    fn centre(fb: &mut [u32], y: i32, s: &str, scale: i32, c: u32) {
        label(
            fb,
            (W as i32 - font::text_width(s, scale)) / 2,
            y,
            s,
            scale,
            c,
        );
    }

    fn panel(fb: &mut [u32], x: usize, y: usize, w: usize, h: usize) {
        for row in y..(y + h).min(H) {
            for p in &mut fb[row * W + x..row * W + (x + w).min(W)] {
                *p = mix(*p, 0x1c1230, 0.72);
            }
        }
    }

    fn mission_list(f: &Faleza, fb: &mut [u32], x: i32, y: i32) {
        label(
            fb,
            x,
            y,
            &format!("{} {}  X{}", tx(3), f.rank + 1, 1 + f.rank),
            2,
            0xffd166,
        );
        for (i, m) in missions(f.rank).iter().enumerate() {
            let name = tx(match m.kind {
                0 => 4,
                1 => 5,
                2 => 6,
                3 => 7,
                _ => 8,
            });
            let now = if f.screen == Screen::Menu {
                0
            } else {
                f.progress(*m).min(m.target)
            };
            let c = if f.done[i] && f.screen != Screen::Menu {
                0x7ee787
            } else {
                0xffffff
            };
            label(
                fb,
                x,
                y + 18 + 14 * i as i32,
                &format!("{name} {now}/{}", m.target),
                2,
                c,
            );
        }
    }

    /// Compact HUD kept inside the middle half of the picture.
    pub fn duel_hud(f: &Faleza, n: usize, fb: &mut [u32]) {
        panel(fb, 200, 6, 240, 42);
        centre(fb, 10, &f.score().to_string(), 4, 0xffffff);
        let who = if n == 0 {
            "P1 ← → ↑ ↓"
        } else {
            "P2 A D W S"
        };
        centre(fb, 36, who, 2, 0xffd166);
        if f.screen == Screen::Menu {
            centre(fb, 190, tx(1), 2, 0xffffff);
        }
        if f.screen == Screen::Paused {
            centre(fb, 190, tx(13), 4, 0xffffff);
        }
        if f.screen == Screen::Over {
            panel(fb, 200, 150, 240, 80);
            centre(fb, 162, tx(11), 2, 0xffd9b0);
            centre(fb, 184, &f.score().to_string(), 5, 0xffffff);
        }
    }

    pub fn hud(f: &Faleza, fb: &mut [u32]) {
        match f.screen {
            Screen::Menu => {
                panel(fb, 16, 20, 608, 46);
                centre(fb, 28, tx(0), 6, 0xffd9b0);
                panel(fb, 16, 90, 230, 70);
                mission_list(f, fb, 24, 98);
                panel(fb, 420, 90, 204, 70);
                label(fb, 428, 98, tx(9), 2, 0xffd166);
                label(
                    fb,
                    428,
                    116,
                    &format!("← {}/{OUTFITS} →", f.outfit + 1),
                    2,
                    0xffffff,
                );
                let next = UNLOCK.iter().find(|&&u| u > f.bank);
                let line = match next {
                    Some(&u) => format!("{} {}/{u}", tx(4), f.bank),
                    None => format!("{} {}", tx(4), f.bank),
                };
                label(fb, 428, 134, &line, 2, 0xffffff);
                if f.top[0] > 0 {
                    panel(fb, 420, 170, 204, 92);
                    label(fb, 428, 178, "TOP 5", 2, 0xffd166);
                    for (i, v) in f.top.iter().enumerate() {
                        label(
                            fb,
                            428,
                            194 + 13 * i as i32,
                            &format!("{}. {v}", i + 1),
                            2,
                            0xffffff,
                        );
                    }
                }
                panel(fb, 16, 326, 608, 62);
                centre(fb, 332, tx(1), 3, 0xffffff);
                centre(fb, 356, tx(2), 2, 0xffd9b0);
                centre(
                    fb,
                    372,
                    &format!("{} {}    {}", tx(10), f.best, tx(14)),
                    2,
                    0xffd166,
                );
            }
            _ => {
                panel(fb, 245, 6, 150, 40);
                centre(fb, 10, &f.score().to_string(), 4, 0xffffff);
                centre(
                    fb,
                    34,
                    &format!("{} {}  X{}", tx(4), f.shells, f.multiplier()),
                    2,
                    0xffd166,
                );
                panel(fb, 490, 6, 144, 30);
                label(fb, 498, 10, &format!("{} {}", tx(10), f.best), 2, 0xffffff);
                label(fb, 498, 24, &format!("{} M", f.dist as u32), 2, 0xffd9b0);
                let mut at = 44;
                for (on, t, name) in [
                    (f.magnet_t > 0.0, f.magnet_t, "M"),
                    (f.double_t > 0.0, f.double_t, "X2"),
                    (f.shield, 0.0, "S"),
                ] {
                    if on {
                        let v = if t > 0.0 {
                            format!("{name} {}", t.ceil())
                        } else {
                            name.to_string()
                        };
                        label(fb, 498, at, &v, 2, 0x8fe3ff);
                        at += 14;
                    }
                }
                if f.tips && f.screen == Screen::Run && f.dist < 90.0 {
                    centre(fb, 70, tx(2), 2, 0xffffff);
                    centre(fb, 86, tx(15), 2, 0xffd166);
                }
                if f.screen == Screen::Paused {
                    panel(fb, 120, 110, 400, 130);
                    centre(fb, 122, tx(13), 4, 0xffffff);
                    mission_list(f, fb, 190, 160);
                }
                if f.screen == Screen::Over {
                    panel(fb, 100, 100, 440, 170);
                    centre(fb, 114, tx(11), 4, 0xffd9b0);
                    centre(fb, 148, &f.score().to_string(), 7, 0xffffff);
                    centre(
                        fb,
                        200,
                        &format!("{} {}   {} {}", tx(10), f.best, tx(4), f.shells),
                        2,
                        0xffd166,
                    );
                    centre(fb, 230, tx(12), 2, 0xffffff);
                }
            }
        }
    }
}
