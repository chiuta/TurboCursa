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

    /// `FZ1;best;bank;rank;outfit;tips`. Hostile text is refused; numbers are clamped.
    pub fn load(&mut self, s: &str) -> bool {
        let p: Vec<&str> = s.trim().split(';').collect();
        if p.len() != 6 || p[0] != "FZ1" {
            return false;
        }
        let n: Vec<u32> = p[1..].iter().filter_map(|v| v.parse().ok()).collect();
        if n.len() != 5 {
            return false;
        }
        self.best = n[0];
        self.bank = n[1];
        self.rank = n[2].min(MAX_RANK);
        let o = (n[3] as usize).min(OUTFITS - 1);
        self.outfit = if self.bank >= UNLOCK[o] { o } else { 0 };
        self.tips = n[4] != 0;
        true
    }

    pub fn save(&self) -> String {
        format!(
            "FZ1;{};{};{};{};{}",
            self.best,
            self.bank,
            self.rank,
            self.outfit,
            u8::from(self.tips)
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
        self.x += (self.lane as f32 * LANE_W - self.x) * (dt * 14.0).min(1.0);

        let old = self.dist;
        self.dist += self.speed() * dt;
        self.score_f += (self.dist - old) * self.multiplier() as f32;
        self.spawn();

        // everything the courier passed during this step
        let (lane, now) = (self.lane, self.dist);
        let mut hit = false;
        let mut i = 0;
        while i < self.things.len() {
            let t = self.things[i];
            if t.lane == lane && t.z > old && t.z <= now {
                let high = self.ramp_t > 0.0;
                match t.kind {
                    Kind::Shell => {
                        self.shells += 1;
                        self.score_f += 2.0 * self.multiplier() as f32;
                        self.things.swap_remove(i);
                        continue;
                    }
                    Kind::Ramp => self.ramp_t = RAMP_T,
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
        if hit {
            self.finish();
        }
    }

    fn finish(&mut self) {
        self.screen = Screen::Over;
        self.over_t = 0.0;
        self.best = self.best.max(self.score());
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

    fn disc(fb: &mut [u32], cx: f32, cy: f32, r: f32, c: u32) {
        let mut y = -r;
        while y <= r {
            let w = (r * r - y * y).max(0.0).sqrt();
            rect(fb, cx - w, cy + y, 2.0 * w, 1.0, c);
            y += 1.0;
        }
    }

    /// Screen position and pixels per metre of a point `z` metres ahead of the courier.
    fn project(x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let s = F / (z + CAM_D).max(1.0);
        (W as f32 / 2.0 + x * s, HOR + (CAM_H - y) * s, s)
    }

    pub fn scene(f: &Faleza, fb: &mut [u32]) {
        // sunset sky
        for y in 0..HOR as usize {
            let t = y as f32 / HOR;
            let c = if t < 0.55 {
                mix(0x2b2160, 0xc2527a, t / 0.55)
            } else {
                mix(0xc2527a, 0xffb26b, (t - 0.55) / 0.45)
            };
            fb[y * W..(y + 1) * W].fill(c);
        }
        disc(fb, 430.0, 122.0, 26.0, 0xffe2a8);
        // sea on the right with the sun's trail, pavement on the left
        for y in HOR as usize..H {
            let d = (y as f32 - HOR) / (H as f32 - HOR);
            fb[y * W..y * W + W / 2].fill(mix(0xd69a7c, 0x8d5f5c, d));
            fb[y * W + W / 2..(y + 1) * W].fill(mix(0xd9829a, 0x1f4a73, d * 1.6));
            if y % 4 == 0 {
                let wob = ((y as f32 * 0.37 + f.anim * 3.0).sin()) * 10.0;
                let w = 8.0 + 30.0 * d;
                rect(fb, 430.0 - w / 2.0 + wob, y as f32, w, 1.0, 0xffd9a0);
            }
        }
        // road, one screen row at a time
        for y in (HOR as usize + 1)..H {
            let z = CAM_H * F / (y as f32 - HOR) - CAM_D;
            let s = F / (z + CAM_D);
            let half = 1.6 * LANE_W * s;
            let cx = W as f32 / 2.0;
            let band = ((z + f.dist) / 3.0).rem_euclid(2.0) < 1.0;
            rect(
                fb,
                cx - half - 0.5 * s,
                y as f32,
                0.5 * s,
                1.0,
                if band { 0xf3d9c0 } else { 0xcda893 },
            );
            rect(
                fb,
                cx + half,
                y as f32,
                0.5 * s,
                1.0,
                if band { 0xf3d9c0 } else { 0xcda893 },
            );
            rect(
                fb,
                cx - half,
                y as f32,
                2.0 * half,
                1.0,
                if band { 0x4a4258 } else { 0x453d52 },
            );
            if band {
                for l in [-0.5f32, 0.5] {
                    rect(
                        fb,
                        cx + l * LANE_W * s - 0.03 * s,
                        y as f32,
                        (0.06 * s).max(1.0),
                        1.0,
                        0xf6e7cf,
                    );
                }
            }
        }
        roadside(f, fb);
        // things, far to near
        let mut order: Vec<&Thing> = f.things.iter().collect();
        order.sort_by(|a, b| b.z.total_cmp(&a.z));
        let split = order.partition_point(|t| t.z - f.dist > 0.0);
        for t in &order[..split] {
            thing(f, fb, t);
        }
        courier(f, fb);
        for t in &order[split..] {
            thing(f, fb, t);
        }
    }

    /// Houses with awnings on the left, palms and lamps on the sea wall, boats on the water.
    fn roadside(f: &Faleza, fb: &mut [u32]) {
        const WALLS: [u32; 5] = [0xf2b880, 0x8fc1b5, 0xe98a7b, 0xf6e0a4, 0xb59ac9];
        for i in (0..16).rev() {
            let k = (f.dist / 9.0) as usize + i;
            let z = k as f32 * 9.0 - f.dist;
            if z < -3.0 {
                continue;
            }
            let h = 5.0 + ((k * 7) % 4) as f32;
            let (x, y, s) = project(-4.6, 0.0, z);
            let w = 4.0 * s;
            rect(fb, x - w, y - h * s, w, h * s, WALLS[k % WALLS.len()]);
            rect(fb, x - w, y - h * s - 0.4 * s, w, 0.4 * s, 0x9c4f4a);
            for floor in 0..2 {
                for col in 0..3 {
                    let wx = x - w + (0.4 + col as f32 * 1.2) * s;
                    let wy = y - (h - 0.8 - floor as f32 * 1.7) * s;
                    let lit = (k + col + floor).is_multiple_of(3);
                    rect(
                        fb,
                        wx,
                        wy,
                        0.6 * s,
                        0.9 * s,
                        if lit { 0xffd98a } else { 0x4c3f66 },
                    );
                }
            }
            let awn = if k.is_multiple_of(2) {
                0x2f8f89
            } else {
                0xc8453c
            };
            rect(fb, x - w * 0.9, y - 2.2 * s, w * 0.8, 0.45 * s, awn);
            // palm or lamp on the sea side
            let (px, py, s) = project(3.2, 0.0, z + 4.0);
            if k.is_multiple_of(2) {
                rect(fb, px - 0.1 * s, py - 4.0 * s, 0.2 * s, 4.0 * s, 0x6b4434);
                for (dx, dy) in [
                    (-1.0, 0.3),
                    (-0.6, -0.2),
                    (0.0, -0.45),
                    (0.6, -0.2),
                    (1.0, 0.3),
                ] {
                    disc(fb, px + dx * s, py - 4.0 * s + dy * s, 0.45 * s, 0x2e6b4f);
                }
            } else {
                rect(fb, px - 0.06 * s, py - 3.0 * s, 0.12 * s, 3.0 * s, 0x2c2440);
                disc(fb, px, py - 3.0 * s, 0.25 * s, 0xffe9a8);
            }
            if k.is_multiple_of(5) {
                let (bx, by, s) = project(12.0, 0.0, z + 8.0);
                rect(fb, bx - 1.2 * s, by - 0.3 * s, 2.4 * s, 0.4 * s, 0x3b2a4a);
                for r in 0..12 {
                    let t = r as f32 / 12.0;
                    rect(
                        fb,
                        bx,
                        by - (2.8 - t * 2.4) * s,
                        t * 1.4 * s,
                        0.22 * s,
                        0xfff1de,
                    );
                }
            }
        }
    }

    fn thing(f: &Faleza, fb: &mut [u32], t: &Thing) {
        let z = t.z - f.dist;
        if !(-4.0..VIEW).contains(&z) {
            return;
        }
        let (x, y, s) = project(t.lane as f32 * LANE_W, 0.0, z);
        match t.kind {
            Kind::Shell => {
                let cy = y - 0.6 * s;
                disc(fb, x, cy, 0.17 * s, 0xfff0f0);
                for i in -1..=1 {
                    rect(
                        fb,
                        x + i as f32 * 0.07 * s,
                        cy - 0.12 * s,
                        1.0,
                        0.24 * s,
                        0xe78a9a,
                    );
                }
                rect(
                    fb,
                    x - 0.06 * s,
                    cy + 0.14 * s,
                    0.12 * s,
                    0.07 * s,
                    0xe78a9a,
                );
            }
            Kind::Barrier => {
                rect(fb, x - 0.42 * s, y - 0.55 * s, 0.84 * s, 0.3 * s, 0xf4f0e8);
                for i in 0..3 {
                    rect(
                        fb,
                        x + (-0.42 + i as f32 * 0.31) * s,
                        y - 0.55 * s,
                        0.16 * s,
                        0.3 * s,
                        0x2f6fd0,
                    );
                }
                for side in [-0.34, 0.26] {
                    rect(fb, x + side * s, y - 0.3 * s, 0.08 * s, 0.3 * s, 0x2c2440);
                }
            }
            Kind::Line => {
                for side in [-0.5, 0.45] {
                    rect(fb, x + side * s, y - 2.1 * s, 0.05 * s, 2.1 * s, 0x5a3d32);
                }
                rect(
                    fb,
                    x - 0.5 * s,
                    y - 2.1 * s,
                    s,
                    (0.04 * s).max(1.0),
                    0x2c2440,
                );
                for (i, c) in [0xffffff, 0x58b4d1, 0xef6f6c].iter().enumerate() {
                    rect(
                        fb,
                        x + (-0.42 + i as f32 * 0.3) * s,
                        y - 2.08 * s,
                        0.24 * s,
                        1.1 * s,
                        *c,
                    );
                }
            }
            Kind::Van => {
                rect(fb, x - 0.45 * s, y - 1.7 * s, 0.9 * s, 1.5 * s, 0x3f7f6a);
                rect(fb, x - 0.36 * s, y - 1.55 * s, 0.72 * s, 0.5 * s, 0xbfe3e8);
                rect(fb, x - 0.4 * s, y - 0.62 * s, 0.14 * s, 0.14 * s, 0xff4d4d);
                rect(fb, x + 0.26 * s, y - 0.62 * s, 0.14 * s, 0.14 * s, 0xff4d4d);
                for side in [-0.45, 0.25] {
                    rect(fb, x + side * s, y - 0.25 * s, 0.2 * s, 0.25 * s, 0x1b1725);
                }
            }
            Kind::Ramp => {
                for r in 0..10 {
                    let u = r as f32 / 10.0;
                    let w = 0.9 - 0.3 * u;
                    rect(
                        fb,
                        x - w / 2.0 * s,
                        y - (u + 0.1) * 0.8 * s,
                        w * s,
                        0.09 * s,
                        mix(0xb5652f, 0xffb25a, u),
                    );
                }
            }
        }
    }

    /// The courier on an electric kick scooter, seen from behind.
    fn courier(f: &Faleza, fb: &mut [u32]) {
        let (jacket, helmet) = COLORS[f.outfit.min(OUTFITS - 1)];
        let mut h = 0.0;
        if f.jump_t > 0.0 {
            h = (std::f32::consts::PI * (1.0 - f.jump_t / JUMP_T)).sin() * 1.1;
        }
        if f.ramp_t > 0.0 {
            h = 2.0 * (f.ramp_t.min(RAMP_T - f.ramp_t) * 4.0).clamp(0.0, 1.0);
        }
        let (x, ground, s) = project(f.x, 0.0, 0.0);
        rect(fb, x - 0.3 * s, ground - 2.0, 0.6 * s, 4.0, 0x2a2438);
        let y = ground - h * s;
        if f.screen == Screen::Over {
            rect(fb, x - 0.6 * s, y - 0.25 * s, 0.9 * s, 0.25 * s, jacket);
            disc(fb, x + 0.45 * s, y - 0.18 * s, 0.17 * s, helmet);
            return;
        }
        let low = if f.slide_t > 0.0 { 0.55 } else { 1.0 };
        let bob = (f.anim * 14.0).sin() * 0.015 * s;
        // wheel, deck and stem
        disc(fb, x, y - 0.14 * s, 0.14 * s, 0x17131f);
        rect(fb, x - 0.2 * s, y - 0.3 * s, 0.4 * s, 0.09 * s, 0xc9ced6);
        // legs, jacket, parcel bag, helmet
        for side in [-0.17, 0.05] {
            rect(
                fb,
                x + side * s,
                y - (0.3 + 0.55 * low) * s,
                0.12 * s,
                0.55 * low * s,
                0x2c3150,
            );
        }
        let hip = y - (0.3 + 0.55 * low) * s + bob;
        rect(
            fb,
            x - 0.27 * s,
            hip - 0.65 * low * s,
            0.54 * s,
            0.67 * low * s,
            jacket,
        );
        rect(
            fb,
            x - 0.2 * s,
            hip - 0.52 * low * s,
            0.4 * s,
            0.4 * low * s,
            0x8a5a36,
        );
        rect(
            fb,
            x - 0.2 * s,
            hip - 0.36 * low * s,
            0.4 * s,
            0.05 * s,
            0xf2d9a6,
        );
        disc(fb, x, hip - (0.65 * low + 0.17) * s, 0.18 * s, helmet);
    }

    /// The stage HUD's `render::text` doubles its scale, so the menus here draw the glyphs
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
