//! Native window front-end (TURBOCURSA 1.18.0).
//!   cargo run --release --features native --bin turbo [-- --versus | --cpu | --career | --demo | --mode NAME | --car RO] [--class sports|city|truck|bus|moped|...] [--level easy|normal|hard|expert|insane] [--weather clear|rain|storm|fog|snow|blizzard|sandstorm|hail|glaze|heatwave|ash|auto] [--surface asphalt|icelake|saltflat|lava|dunes|bog|auto] [--time auto|dawn|day|dusk|night] [--tyre auto|road|rain|snow|offroad] [--setup balanced|sprint|downforce|economy] [--rank N] [--colorblind protan|deutan|tritan|contrast] [--assist 0-3] [--slow 40-100] [--large] [--faleza] [--duel] [--rally] [--champ TCC1-...|7|10|15] [--tour] [--ghost FILE|TG1;...] [--ghost-export SEED] [--pack 8-16 [--inverted] [--qualify]] [--players 3|4 [--humans N]] [--garage] [--buy 0-3] [--weekly] [--music 0-3] [--mph] [--keys 0-3] [--secret CODE] [--daily] [--design] [--code TCS1-...] [--seed N] [--lang xx]
//!   modes: campaign timetrial endless rush collector slalom mirror blackout zen (or 0-8)
//! Photo mode: P on/off (arrows move the camera, Up/Down scrub, Space+Up/Down height), H shows the HUD, C saves a PNG.
//! Ghost: the best finished run of a stage is saved (~/.turbocursa_ghost_<mode>_<seed>) and raced next time.
//! Gamepad (Linux, /dev/input/js0): sticks or d-pad steer, RT/A gas, LT/B brake, X turbo, Start enter, Select back, LB/RB gears, Y manual.
//! Gears: E up, Q down, T manual/automatic. Backspace: back to the vehicle / service screens.
//! Stage designer: --design (Enter drives the stage, Backspace edits it); --code shares a stage as a short typo-checked code.
//! The profile (rank 0-999, streak, daily budget) lives in ~/.turbocursa_profile.
//! Add `--features audio` for sound (cpal). P1: arrows + Space; P2 (versus): WASD + Left Shift.
use minifb::{Key, KeyRepeat, Scale, Window, WindowOptions};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use turbocursa::career_ui::CareerApp;
use turbocursa::cars::CarSpec;
use turbocursa::game::*;
use turbocursa::profile::GameResult;
use turbocursa::versus::Versus;
use turbocursa::{render, H, W};

#[cfg(feature = "audio")]
mod native_audio {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::{Arc, Mutex};
    use turbocursa::audio::{AudioParams, Synth};

    pub struct AudioOut {
        shared: Arc<Mutex<(Synth, AudioParams)>>,
        _stream: cpal::Stream,
    }

    impl AudioOut {
        pub fn new(seed: u64) -> Option<AudioOut> {
            let host = cpal::default_host();
            let dev = host.default_output_device()?;
            let cfg = dev.default_output_config().ok()?;
            if cfg.sample_format() != cpal::SampleFormat::F32 {
                return None;
            }
            let sr = cfg.sample_rate().0 as f32;
            let ch = cfg.channels() as usize;
            let shared = Arc::new(Mutex::new((Synth::new(sr, seed), AudioParams::default())));
            let s2 = shared.clone();
            let mut pair: Vec<f32> = Vec::new();
            let stream = dev
                .build_output_stream(
                    &cfg.into(),
                    move |data: &mut [f32], _| {
                        let frames = data.len() / ch;
                        if pair.len() < frames * 2 {
                            pair.resize(frames * 2, 0.0);
                        }
                        let mut g = s2.lock().unwrap();
                        let p = g.1;
                        g.0.render_stereo(&mut pair[..frames * 2], &p);
                        // stereo: left and right go to the first two channels; a mono device gets
                        // the average, surround layouts repeat the pair on the remaining channels
                        for (i, f) in data.chunks_mut(ch).enumerate() {
                            let (l, r) = (pair[2 * i], pair[2 * i + 1]);
                            if ch == 1 {
                                f[0] = (l + r) * 0.5;
                            } else {
                                for (c, v) in f.iter_mut().enumerate() {
                                    *v = if c % 2 == 0 { l } else { r };
                                }
                            }
                        }
                    },
                    |e| eprintln!("audio error: {e}"),
                    None,
                )
                .ok()?;
            stream.play().ok()?;
            Some(AudioOut {
                shared,
                _stream: stream,
            })
        }

        pub fn set(&self, p: AudioParams) {
            self.shared.lock().unwrap().1 = p;
        }
    }
}

/// Reads a small text file (saves, ghosts, settings); anything over 2 MB is refused instead of loaded.
/// `--atlas X,Y` -> the tile of the Living Atlas (no coordinates: the origin).
fn atlas_arg(v: &str) -> (i32, i32) {
    let mut it = v.split(',').map(|n| n.trim().parse::<i32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0))
}

fn read_small<P: AsRef<std::path::Path>>(path: P) -> std::io::Result<String> {
    use std::io::Read;
    let mut s = String::new();
    std::fs::File::open(path)?
        .take(2 << 20)
        .read_to_string(&mut s)?;
    Ok(s)
}

/// Writes through a temporary file and renames it over the target, so a crash or a full disk
/// never leaves a half-written save behind.
fn write_atomic<P: AsRef<std::path::Path>, C: AsRef<[u8]>>(
    path: P,
    data: C,
) -> std::io::Result<()> {
    let path = path.as_ref();
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn ghost_file(g: &Game) -> std::path::PathBuf {
    std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join(format!(".turbocursa_ghost_{}_{}", g.mode as u8, g.seed))
}

fn load_ghost(g: &mut Game) {
    let txt = read_small(ghost_file(g)).unwrap_or_default();
    g.set_ghost(turbocursa::ghost::Ghost::decode(&txt));
}

/// Keeps the faster of the stored ghost and the finished run.
fn save_ghost(g: &Game) {
    let Some(new) = g.make_ghost() else { return };
    let old = read_small(ghost_file(g))
        .ok()
        .and_then(|t| turbocursa::ghost::Ghost::decode(&t));
    if old.as_ref().is_none_or(|o| new.beats(o)) {
        let _ = write_atomic(ghost_file(g), new.encode());
    }
}

/// Characters typed in the window (the code field of the options page).
struct CharSink(std::rc::Rc<std::cell::RefCell<Vec<char>>>);

impl minifb::InputCallback for CharSink {
    fn add_char(&mut self, c: u32) {
        if let Some(c) = char::from_u32(c) {
            let mut v = self.0.borrow_mut();
            if v.len() < 256 {
                v.push(c);
            }
        }
    }
}

/// Stores an imported ghost when it beats the one already kept for that stage.
fn import_ghost(gh: &turbocursa::ghost::Ghost) {
    let path = std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join(format!(".turbocursa_ghost_{}_{}", gh.mode, gh.seed));
    let old = read_small(&path)
        .ok()
        .and_then(|t| turbocursa::ghost::Ghost::decode(&t));
    if old.as_ref().is_none_or(|o| gh.beats(o)) {
        let _ = write_atomic(&path, gh.encode());
    }
}

enum Mode {
    Single(Box<Game>),
    Versus(Box<Versus>),
    Multi(Box<turbocursa::multi::Multi>),
    Career(Box<CareerApp>),
    Pick(Box<turbocursa::pick::PickApp>),
    Rally(Box<turbocursa::rally::RallyApp>),
    Design(Box<turbocursa::design::DesignApp>),
    Faleza(Box<turbocursa::faleza::Faleza>),
    Duel(Box<turbocursa::faleza::Duel>),
}

const KNOWN_FLAGS: &[&str] = &[
    "--assist",
    "--hd",
    "--res",
    "--buy",
    "--car",
    "--career",
    "--champ",
    "--class",
    "--code",
    "--showcase",
    "--record",
    "--echo",
    "--faleza",
    "--duel",
    "--verify",
    "--board",
    "--letter",
    "--answer",
    "--name",
    "--school",
    "--descent",
    "--melody",
    "--atlas",
    "--midi",
    "--film",
    "--out",
    "--size",
    "--fps",
    "--word",
    "--colorblind",
    "--cpu",
    "--daily",
    "--demo",
    "--design",
    "--garage",
    "--ghost",
    "--ghost-export",
    "--humans",
    "--inverted",
    "--keys",
    "--kmh",
    "--lang",
    "--large",
    "--level",
    "--mode",
    "--mode-index",
    "--mph",
    "--music",
    "--nopick",
    "--pack",
    "--players",
    "--qualify",
    "--rally",
    "--rank",
    "--secret",
    "--seed",
    "--setup",
    "--slow",
    "--surface",
    "--time",
    "--tour",
    "--tyre",
    "--versus",
    "--weather",
    "--weekly",
    "--help",
    "--version",
];

const USAGE: &str = "TURBOCURSA - pseudo-3D arcade racer

Usage: turbocursa [OPTIONS]
       turbocursa check-update [--lang xx]   is there a newer version? (asks api.github.com, which sees your IP; downloads nothing)

Play:    --faleza  --daily  --weekly  --career  --rally  --tour  --champ 7|10|15|TCC1-...  --design  --code TCS1-...
Modes:   --mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen
Versus:  --versus  --cpu  --players 3|4 [--humans N]  --pack 8-16 [--inverted] [--qualify]
Car:     --car RO  --class sports|sedan|city|truck|...  --level easy|normal|hard|expert|insane
World:   --weather clear|rain|storm|fog|snow|...|auto  --surface asphalt|icelake|...|auto  --time auto|dawn|day|dusk|night
Access:  --colorblind protan|deutan|tritan|contrast  --assist 0-3  --slow 40-100  --calm (reduced motion)  --hd or --res hd|2k|3k|4k|8k (sharp upscale, borderless)  --large  --lang en|ro|fr|it|es|pt|de|hu
Extras:  --demo (the pilot drives every level)  --garage  --music 0-3  --mph  --keys 0-3  --seed N  --nopick
Stages:  --melody NOTES  --atlas X,Y  --midi FILE (the road as a melody)  --descent [SEED]  --showcase [1-12]  --word TEXT (the road of a text)  --echo (Endless: your past laps return as traffic)
Runs:    --board DIR  --letter RUN|LETTER [--name N] [--answer RUN]  --school [N RUN]  --record FILE (with a coded stage)  --verify FILE  --film FILE --out DIR [--size WxH] [--fps 10|12|15|20|30|60]
Other:   -h, --help  -V, --version

In a race: arrows steer, Space turbo, Esc pause (Enter restarts, Esc resumes), P photo mode.
";

/// Interface language: --lang xx, else $LC_ALL / $LANG, else English.
fn ui_lang(args: &[String]) -> turbocursa::i18n::Lang {
    args.iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1).cloned())
        .or_else(|| std::env::var("LC_ALL").ok())
        .or_else(|| std::env::var("LANG").ok())
        .and_then(|s| turbocursa::i18n::Lang::parse(&s))
        .unwrap_or(turbocursa::i18n::Lang::En)
}

/// `turbocursa check-update`: says who is contacted, asks, reports. Exit code 0 when answered.
fn check_update(lang: turbocursa::i18n::Lang) -> i32 {
    use turbocursa::update::{self, Outcome};
    let current = env!("CARGO_PKG_VERSION");
    println!("{}", update::notice(lang));
    let outcome = update::check(current);
    println!("{}", update::message(&outcome, current, lang));
    i32::from(!matches!(outcome, Outcome::Latest | Outcome::Newer(_)))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("turbocursa {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if let Some(bad) = args
        .iter()
        .find(|a| a.starts_with('-') && !KNOWN_FLAGS.contains(&a.as_str()) && a.as_str() != "-")
    {
        eprintln!("turbocursa: unknown option '{bad}'\nTry 'turbocursa --help'.");
        std::process::exit(2);
    }
    // `check-update`: the one thing that uses the network, and only when typed
    let first = if args.first().is_some_and(|a| a == "--lang") {
        2
    } else {
        0
    };
    if args.get(first).is_some_and(|a| a == "check-update") {
        std::process::exit(check_update(ui_lang(&args)));
    }
    if let Some(i) = args.iter().position(|a| a == "--res") {
        if args
            .get(i + 1)
            .is_none_or(|v| turbocursa::hd::Res::parse(v).is_none())
        {
            eprintln!("turbocursa: --res needs one of: hd, 2k, 3k, 4k, 8k");
            std::process::exit(2);
        }
    }
    let cpu = args.iter().any(|a| a == "--cpu");
    let career = args.iter().any(|a| a == "--career");
    // --car RO | 17 | random : fit a country's car (livery + handling profile)
    let car_arg = args
        .iter()
        .position(|a| a == "--car")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let ncty = turbocursa::career::ncountries();
    let arg = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    // --verify FILE|CODE: replay a recorded run without a window and print what it really scored
    if let Some(src) = arg("--verify") {
        let txt = read_small(&src).unwrap_or(src);
        match turbocursa::run::Run::decode(&txt) {
            Some(run) => {
                let o = run.replay();
                println!(
                    "stage {}\nfinished {}\nseconds {:.3}\nscore {}\ndistance {:.0}\nsteps {}",
                    run.stage.encode(),
                    o.finished,
                    o.secs,
                    o.score,
                    o.dist,
                    o.steps
                );
            }
            None => {
                eprintln!("invalid run code");
                std::process::exit(1);
            }
        }
        return;
    }
    // --board DIR [--out FILE]: replay every *.tcr in DIR and print the verified leaderboard
    if let Some(dir) = arg("--board") {
        let mut v = Vec::new();
        let mut bad = 0;
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut paths: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                if p.extension().and_then(|e| e.to_str()) != Some("tcr") {
                    continue;
                }
                match read_small(&p)
                    .ok()
                    .and_then(|t| turbocursa::board::parse_entry(&t))
                {
                    Some(e) if e.outcome.finished => v.push(e),
                    _ => {
                        bad += 1;
                        eprintln!("rejected: {}", p.display());
                    }
                }
            }
        }
        let md = turbocursa::board::markdown(&turbocursa::board::rank(v));
        match arg("--out") {
            Some(f) => std::fs::write(f, &md).expect("write board"),
            None => print!("{md}"),
        }
        std::process::exit(if bad > 0 { 2 } else { 0 });
    }
    // --letter RUNFILE [--name N]: write a challenge letter; --letter LETTER --answer RUNFILE: reply
    if let Some(src) = arg("--letter") {
        let txt = read_small(&src).unwrap_or(src);
        if let Some(l) = turbocursa::board::letter_open(&txt) {
            println!(
                "letter from {}: stage {} to beat {:.3} s",
                l.name,
                l.run.stage.encode(),
                l.outcome.secs
            );
            if let Some(a) = arg("--answer") {
                let at = read_small(&a).unwrap_or(a);
                let Some(r) = turbocursa::run::Run::decode(&at) else {
                    eprintln!("invalid run code");
                    std::process::exit(1);
                };
                use turbocursa::board::Verdict::*;
                match turbocursa::board::letter_answer(&l, &r) {
                    Won(d) => println!("answer wins by {d:.3} s"),
                    Lost(d) => println!("answer loses by {d:.3} s"),
                    WrongStage => {
                        println!("answer is on another stage");
                        std::process::exit(1)
                    }
                    NotFinished => {
                        println!("answer never finished");
                        std::process::exit(1)
                    }
                }
            }
        } else {
            let first = txt.lines().next().unwrap_or("").trim().to_string();
            let Some(r) = turbocursa::run::Run::decode(&first) else {
                eprintln!("neither a letter nor a run");
                std::process::exit(1);
            };
            println!(
                "{}",
                turbocursa::board::letter_make(&arg("--name").unwrap_or_default(), &r)
            );
        }
        return;
    }
    // --school [N [RUN]]: list the lessons, or grade a recorded run for lesson N (1-4)
    if let Some(a) = arg("--school") {
        if let Some(l) = arg("--lang").and_then(|v| turbocursa::i18n::Lang::parse(&v)) {
            turbocursa::i18n::set_lang(l);
        }
        let l = turbocursa::i18n::lang();
        let n: usize = a.parse().unwrap_or(0);
        if n == 0 || n > turbocursa::school::LESSONS.len() {
            for (i, ls) in turbocursa::school::LESSONS.iter().enumerate() {
                println!(
                    "{}. {} (showcase stage {}): {}",
                    i + 1,
                    turbocursa::school::title(l, i),
                    ls.stage,
                    turbocursa::school::tip(l, i)
                );
            }
            println!("drive one with: turbo --showcase STAGE --record run.tcr, grade with: turbo --school N run.tcr");
            return;
        }
        let rf = std::env::args()
            .skip_while(|x| x != "--school")
            .nth(2)
            .unwrap_or_default();
        let txt = read_small(&rf).unwrap_or(rf);
        let Some(run) = turbocursa::run::Run::decode(&txt) else {
            eprintln!("invalid run code");
            std::process::exit(1);
        };
        match turbocursa::school::grade(n - 1, &run) {
            Some(g) => {
                println!(
                    "{}: {} (measured {:.1}, finished {})",
                    turbocursa::school::title(l, n - 1),
                    if g.pass { "PASSED" } else { "not yet" },
                    g.value,
                    g.finished
                );
                std::process::exit(if g.pass { 0 } else { 3 });
            }
            None => {
                eprintln!("this run is not on that lesson's stage");
                std::process::exit(1);
            }
        }
    }
    // --midi FILE (with --code, --showcase, --melody or --atlas): the road as a melody
    if let Some(out) = arg("--midi") {
        let c = arg("--code")
            .and_then(|c| turbocursa::share::StageCode::decode(&c))
            .or_else(|| {
                arg("--showcase")
                    .and_then(|n| n.parse().ok())
                    .and_then(turbocursa::showcase::stage)
            })
            .or_else(|| arg("--melody").and_then(|m| turbocursa::partitura::stage_from_melody(&m)))
            .or_else(|| {
                arg("--atlas").map(|v| {
                    let (x, y) = atlas_arg(&v);
                    turbocursa::atlas::tile(x, y)
                })
            });
        let Some(c) = c else {
            eprintln!("--midi needs a stage: --code CODE, --showcase N, --melody \"C4 E4 G4\" or --atlas X,Y");
            std::process::exit(2);
        };
        let notes = turbocursa::partitura::road_notes(&c.game().track, 64);
        std::fs::write(&out, turbocursa::partitura::midi(&notes)).expect("write midi");
        println!(
            "{} notes written to {out} for stage {}",
            notes.len(),
            c.encode()
        );
        return;
    }
    // --film FILE|CODE --out DIR [--size WxH] [--fps N]: render a recorded run natively at any
    // size with moving film cameras, as numbered PNG frames
    if let Some(src) = arg("--film") {
        let txt = read_small(&src).unwrap_or(src);
        let Some(run) = turbocursa::run::Run::decode(&txt) else {
            eprintln!("invalid run code");
            std::process::exit(1);
        };
        let (fw, fh) = arg("--size")
            .and_then(|v| {
                let (a, b) = v.split_once(['x', 'X'])?;
                Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))
            })
            .filter(|(a, b)| (64..=7680).contains(a) && (40..=4320).contains(b))
            .unwrap_or((1280, 720));
        let fps = arg("--fps")
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|f| [10, 12, 15, 20, 30, 60].contains(f))
            .unwrap_or(30);
        let dir =
            std::path::PathBuf::from(arg("--out").unwrap_or_else(|| "turbocursa_film".into()));
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("cannot create {}: {e}", dir.display());
            std::process::exit(1);
        }
        let every = 60 / fps;
        let mut fb = vec![0u32; fw * fh];
        let mut n = 0usize;
        let mut failed = false;
        let o = run.replay_with(|g, step| {
            if step % every == 0 && !failed {
                turbocursa::run::film_frame(g, step as f32 * turbocursa::run::DT, &mut fb, fw, fh);
                n += 1;
                let f = dir.join(format!("frame_{n:06}.png"));
                failed = std::fs::write(&f, turbocursa::png::encode(&fb, fw, fh)).is_err();
            }
        });
        if failed {
            eprintln!("could not write frames to {}", dir.display());
            std::process::exit(1);
        }
        println!(
            "{n} frames of {fw}x{fh} at {fps} fps in {} ({:.1} s of driving)",
            dir.display(),
            o.secs
        );
        println!(
            "to make a video: ffmpeg -framerate {fps} -i {}/frame_%06d.png -pix_fmt yuv420p film.mp4",
            dir.display()
        );
        return;
    }
    if args.iter().any(|a| a == "--showcase") && arg("--showcase").is_none() {
        for (i, c) in turbocursa::showcase::codes().iter().enumerate() {
            println!("{:2}  {}", i + 1, c);
        }
        return;
    }
    // settings: --music 0-3 (normal, calm, drive, off), --mph, --keys 0-3, --secret CODE (paint jobs)
    let set_path = std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join(".turbocursa_settings");
    let mut settings =
        turbocursa::settings::Settings::decode(&read_small(&set_path).unwrap_or_default());
    if let Some(m) = arg("--music").and_then(|s| s.parse().ok()) {
        settings.music = m;
    }
    if args.iter().any(|a| a == "--mph") {
        settings.mph = true;
    }
    if args.iter().any(|a| a == "--kmh") {
        settings.mph = false;
    }
    if let Some(k) = arg("--keys").and_then(|s| s.parse().ok()) {
        settings.keys = k;
    }
    if let Some(code) = arg("--secret") {
        match turbocursa::settings::secret_code(&code) {
            Some(l) => {
                settings.livery = l;
                println!("secret paint unlocked");
            }
            None => eprintln!("unknown secret code"),
        }
    }
    let mut settings = settings.sanitized();
    settings.apply();
    let _ = write_atomic(&set_path, settings.encode());
    // garage: coins from play buy upgrades (--garage shows them, --buy 0-3 buys the next level)
    let gar_path = std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join(".turbocursa_garage");
    // best score per mode (index = mode number), for the NEW BEST banner
    let best_path = std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join(".turbocursa_best");
    let mut best: Vec<u32> = read_small(&best_path)
        .unwrap_or_default()
        .split_whitespace()
        .take(16)
        .map(|w| w.parse().unwrap_or(0))
        .collect();
    best.resize(16, 0);
    let mut run_prev = 0u32;
    let mut garage = turbocursa::garage::Garage::decode(&read_small(&gar_path).unwrap_or_default());
    if let Some(i) = arg("--buy").and_then(|s| s.parse::<usize>().ok()) {
        if garage.buy(i) {
            println!("bought: {}", turbocursa::garage::NAMES[i]);
            let _ = write_atomic(&gar_path, garage.encode());
        } else {
            eprintln!("cannot buy that upgrade (not enough coins or already maxed)");
        }
    }
    if args.iter().any(|a| a == "--garage") || arg("--buy").is_some() {
        println!("coins {} | {}", garage.coins, garage.status());
        return;
    }
    garage.apply();
    let stock = args.iter().any(|a| {
        a == "--daily"
            || a == "--weekly"
            || a == "--code"
            || a == "--showcase"
            || a == "--word"
            || a == "--descent"
            || a == "--melody"
            || a == "--atlas"
    });
    turbocursa::garage::set_stock(stock);
    let weekly_on = args.iter().any(|a| a == "--weekly");
    let daily_cfg = if args.iter().any(|a| a == "--daily") {
        Some(turbocursa::daily::for_day(turbocursa::profile::today()))
    } else if weekly_on {
        Some(turbocursa::daily::weekly(turbocursa::daily::week_of(
            turbocursa::profile::today(),
        )))
    } else {
        None
    };
    // vehicle class and difficulty: --class / --level skip the selection screen; --nopick too
    let class_i = std::cell::Cell::new(
        arg("--class")
            .and_then(|s| turbocursa::cars::VehicleClass::parse(&s))
            .map_or(daily_cfg.map_or(0, |d| d.class), |c| c.index()),
    );
    let level_i = std::cell::Cell::new(
        arg("--level")
            .and_then(|s| turbocursa::game::Difficulty::parse(&s))
            .map_or(daily_cfg.map_or(1, |d| d.level), |l| l.index()),
    );
    // weather / surface menu indices: 0 = automatic
    let env_i = std::cell::Cell::new((
        arg("--weather")
            .and_then(|s| turbocursa::env::Weather::parse(&s))
            .map_or(daily_cfg.map_or(0, |d| d.weather), |w| w.index() + 1),
        arg("--surface")
            .and_then(|s| turbocursa::env::Surface::parse(&s))
            .map_or(daily_cfg.map_or(0, |d| d.surface), |s| s.index() + 1),
    ));
    // equipment (service) and time of day: 0 = automatic
    let equip = std::cell::Cell::new((
        arg("--tyre")
            .and_then(|s| turbocursa::env::Tyre::parse(&s).map(|t| t.index() + 1))
            .unwrap_or(0),
        arg("--setup")
            .and_then(|s| turbocursa::env::Setup::parse(&s))
            .map_or(0, |s| s.index()),
    ));
    let time_i = arg("--time")
        .and_then(|s| match s.as_str() {
            "dawn" => Some(1),
            "day" => Some(2),
            "dusk" => Some(3),
            "night" => Some(4),
            _ => None,
        })
        .unwrap_or(daily_cfg.map_or(0, |d| d.time));
    // accessibility
    if let Some(f) = arg("--colorblind").and_then(|s| turbocursa::access::parse_filter(&s)) {
        turbocursa::access::set_filter(f);
    }
    turbocursa::access::set_calm(args.iter().any(|a| a == "--calm"));
    let assist: u8 = arg("--assist").and_then(|s| s.parse().ok()).unwrap_or(0);
    let speed_cap: f32 = arg("--slow")
        .and_then(|s| s.parse::<f32>().ok())
        .map_or(1.0, |p| p / 100.0);
    let large = args.iter().any(|a| a == "--large");
    let pick_on = daily_cfg.is_none()
        && !args.iter().any(|a| {
            a == "--career"
                || a == "--nopick"
                || a == "--class"
                || a == "--level"
                || a == "--weather"
                || a == "--surface"
        });
    let car1 = |seed: u64| -> CarSpec {
        let c = match car_arg.as_deref() {
            None => CarSpec::default(),
            Some("random") => CarSpec::for_country(
                (turbocursa::career::splitmix(seed ^ 0xC4) % ncty as u64) as usize,
            ),
            Some(c) => {
                let up = c.to_ascii_uppercase();
                let idx = turbocursa::career::COUNTRIES
                    .iter()
                    .position(|x| x.code == up)
                    .or_else(|| c.parse::<usize>().ok().filter(|&i| i < ncty));
                idx.map(CarSpec::for_country).unwrap_or_default()
            }
        };
        c.with_class(turbocursa::cars::VehicleClass::from_index(class_i.get()))
    };
    let level = || turbocursa::game::Difficulty::from_index(level_i.get());
    let car2 = |seed: u64| {
        CarSpec::for_country((turbocursa::career::splitmix(seed) % ncty as u64) as usize)
    };
    // --ghost FILE|TG1;...: import a friend's ghost (it becomes the ghost of that stage if faster);
    // --ghost-export seed [mode]: print the stored ghost of a stage as a shareable code
    if let Some(src) = arg("--ghost") {
        let txt = read_small(&src).unwrap_or(src);
        match turbocursa::ghost::Ghost::decode(&txt) {
            Some(gh) => {
                let path = std::env::var("HOME")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_default()
                    .join(format!(".turbocursa_ghost_{}_{}", gh.mode, gh.seed));
                let old = read_small(&path)
                    .ok()
                    .and_then(|t| turbocursa::ghost::Ghost::decode(&t));
                if old.as_ref().is_none_or(|o| gh.beats(o)) {
                    let _ = write_atomic(&path, gh.encode());
                    println!(
                        "ghost imported: stage {} mode {} ({:.1} s)",
                        gh.seed, gh.mode, gh.secs
                    );
                } else {
                    println!("you already have a faster ghost for that stage");
                }
            }
            None => eprintln!("invalid ghost code"),
        }
        return;
    }
    if let Some(sd) = arg("--ghost-export") {
        let mode = arg("--mode-index").unwrap_or_else(|| "0".into());
        let path = std::env::var("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default()
            .join(format!(".turbocursa_ghost_{mode}_{sd}"));
        match read_small(path) {
            Ok(t) => println!("{}", t.trim()),
            Err(_) => eprintln!("no ghost stored for that stage"),
        }
        return;
    }
    let rally = args.iter().any(|a| a == "--rally");
    // --champ TCC1-... | 7 | 10 | 15 : a long championship; --tour [N]: the eight-stage tour of a country
    let champ_cfg: Option<turbocursa::champ::ChampCode> = {
        let seed0 = arg("--seed")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(1);
        let fresh = |kind: u8| {
            turbocursa::champ::ChampCode::from_seed(seed0, kind, class_i.get(), level_i.get())
        };
        match arg("--champ") {
            Some(c) => match turbocursa::champ::ChampCode::decode(&c) {
                Some(cc) => Some(cc),
                None => match c.as_str() {
                    "7" => Some(fresh(0)),
                    "10" => Some(fresh(1)),
                    "15" => Some(fresh(2)),
                    _ => {
                        eprintln!("invalid championship code (TCC1-... or 7 / 10 / 15)");
                        None
                    }
                },
            },
            None if args.iter().any(|a| a == "--tour") => Some(fresh(turbocursa::champ::TOUR_KIND)),
            None => None,
        }
    };
    if let Some(c) = champ_cfg {
        println!("championship code: {} ({} stages)", c.encode(), c.stages());
    }
    let versus = args.iter().any(|a| a == "--versus") || cpu;
    let gmode = args
        .iter()
        .position(|a| a == "--mode")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| turbocursa::game::Mode::parse(s))
        .unwrap_or_else(|| {
            daily_cfg.map_or(turbocursa::game::Mode::Campaign, |d| {
                turbocursa::game::Mode::from_index(d.mode)
            })
        });
    turbocursa::i18n::set_lang(ui_lang(&args));
    // --daily: the stage of the day, with the same vehicle, level and conditions for everybody
    let mut seed: u64 = if let Some(d) = daily_cfg {
        d.seed
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(1)
            % 100_000
    };
    if let Some(i) = args.iter().position(|a| a == "--seed") {
        seed = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(seed);
    }
    let title = if career {
        "TURBOCURSA - career"
    } else if versus {
        "TURBOCURSA - versus"
    } else {
        "TURBOCURSA"
    };
    // High resolution (--res hd|2k|3k|4k|8k, --hd = Full HD): a borderless window of that frame size,
    // the picture scaled to it with a sharp filter
    let res = args
        .iter()
        .position(|a| a == "--res")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| turbocursa::hd::Res::parse(v))
        .or_else(|| {
            args.iter()
                .any(|a| a == "--hd")
                .then_some(turbocursa::hd::Res::Hd)
        });
    let mut win = if let Some(r) = res {
        let (fw, fh) = r.frame();
        Window::new(
            title,
            fw,
            fh,
            WindowOptions {
                borderless: true,
                scale: Scale::X1,
                ..WindowOptions::default()
            },
        )
    } else {
        Window::new(
            title,
            W,
            H,
            WindowOptions {
                scale: if large { Scale::X4 } else { Scale::X2 },
                ..WindowOptions::default()
            },
        )
    }
    .expect("window");
    if res.is_some() {
        win.set_position(0, 0);
    }
    let mut hd_up = turbocursa::hd::Upscaler::new(res.unwrap_or(turbocursa::hd::Res::Hd));
    let mut hd_buf = vec![
        0u32;
        res.map_or(0, |r| {
            let (fw, fh) = r.frame();
            fw * fh
        })
    ];
    win.set_target_fps(60);
    let typed = std::rc::Rc::new(std::cell::RefCell::new(Vec::<char>::new()));
    win.set_input_callback(Box::new(CharSink(typed.clone())));
    let quit = std::cell::Cell::new(false);
    let save_path = std::env::var("HOME")
        .map(|h| std::path::PathBuf::from(h).join(".turbocursa_career"))
        .unwrap_or_else(|_| std::path::PathBuf::from("turbocursa_career.sav"));
    let prof_path = std::env::var("HOME")
        .map(|h| std::path::PathBuf::from(h).join(".turbocursa_profile"))
        .unwrap_or_else(|_| std::path::PathBuf::from("turbocursa_profile.sav"));
    let mut profile =
        turbocursa::profile::Profile::decode(&read_small(&prof_path).unwrap_or_default());
    profile.begin_day(turbocursa::profile::today());
    if !profile.unlocked(class_i.get()) {
        eprintln!(
            "vehicle still locked: earn it with clean cities, deliveries and daily challenges"
        );
        class_i.set(0);
    }
    let rank_override: Option<u16> = arg("--rank").and_then(|s| s.parse().ok());
    let rank_now =
        |p: &turbocursa::profile::Profile| rank_override.unwrap_or_else(|| p.rank()).min(999);
    let mut session = 0.0f32; // seconds of play since the last break
    let mut photo_n = 1u32;
    let mut last_score: Option<(u32, f32)> = None;
    let mut counted = false; // the current game is already booked
    let tyre_of = |i: usize| (i > 0).then(|| turbocursa::env::Tyre::from_index(i - 1));
    // --pack N [--inverted] [--qualify]: a visible pack of N cars (8-16) on the grid; --qualify
    // first drives a timed lap whose time decides the starting slot
    let pack_n = std::cell::Cell::new(arg("--pack").and_then(|s| s.parse::<usize>().ok()));
    // the reputation each city holds of this driver, kept between runs
    let civic_path = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join(".turbocursa_cities");
    let civic = std::cell::RefCell::new(turbocursa::civic::Reputation::decode(
        &read_small(&civic_path).unwrap_or_default(),
    ));
    // --echo: in Endless, the cars you drove in your last three laps come back as traffic
    let echo_on = args.iter().any(|a| a == "--echo");
    let pack_inv = std::cell::Cell::new(args.iter().any(|a| a == "--inverted"));
    let qualify = pack_n.get().is_some() && args.iter().any(|a| a == "--qualify");
    let qual_slot = std::cell::Cell::new(None::<usize>);
    let pack_cfg = || {
        pack_n.get().map(|n| turbocursa::pack::PackCfg {
            n,
            inverted: pack_inv.get(),
            slot: qual_slot.get(),
        })
    };
    // --players 3|4 [--humans N]: 2x2 split screen, the cars beyond the humans are driven by the autopilot
    let players = std::cell::Cell::new(
        arg("--players")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0),
    );
    let humans: usize = arg("--humans").and_then(|s| s.parse().ok()).unwrap_or(2);
    let make = |s: u64, rank: u16| {
        use turbocursa::launch::{decide, Launch};
        let kind = decide(players.get(), career, champ_cfg.is_some(), rally, versus);
        if kind == Launch::Multi {
            let mut m = turbocursa::multi::Multi::new(s, players.get(), humans);
            m.set_cars(&[car1(s), car1(s + 1), car1(s + 2), car1(s + 3)]);
            m.set_level(level());
            m.set_env(env_i.get().0, env_i.get().1);
            m.set_time(time_i);
            m.set_rank(rank);
            Mode::Multi(Box::new(m))
        } else if kind == Launch::Career {
            let saved = read_small(&save_path).ok();
            Mode::Career(Box::new(CareerApp::new(s, saved.as_deref())))
        } else if let (Launch::Champ, Some(c)) = (kind, champ_cfg) {
            Mode::Rally(Box::new(c.app()))
        } else if kind == Launch::Rally {
            Mode::Rally(Box::new(turbocursa::rally::RallyApp::new(
                s,
                class_i.get(),
                level_i.get(),
            )))
        } else if kind == Launch::Versus {
            let mut v = if cpu {
                Versus::new_cpu(s)
            } else {
                Versus::new(s)
            };
            v.set_cars(car1(s), car2(s));
            v.set_level(level());
            v.set_env(env_i.get().0, env_i.get().1);
            v.set_time(time_i);
            v.set_equipment(
                tyre_of(equip.get().0),
                turbocursa::env::Setup::from_index(equip.get().1),
            );
            v.set_rank(rank);
            v.set_access(assist, speed_cap);
            Mode::Versus(Box::new(v))
        } else {
            let qualifying = qualify && qual_slot.get().is_none();
            let mut g = Game::new_mode(
                s,
                if qualifying {
                    turbocursa::game::Mode::TimeTrial
                } else {
                    gmode
                },
            );
            g.set_car(car1(s));
            g.set_level(level());
            g.set_env(env_i.get().0, env_i.get().1);
            g.set_time(time_i);
            g.set_equipment(
                tyre_of(equip.get().0),
                turbocursa::env::Setup::from_index(equip.get().1),
            );
            g.set_rank(rank);
            g.set_access(assist, speed_cap);
            g.set_echo(echo_on);
            civic.borrow().apply(&mut g);
            load_ghost(&mut g);
            if !qualifying {
                g.set_pack(pack_cfg());
            }
            Mode::Single(Box::new(g))
        }
    };
    let extras_now = |st: &turbocursa::settings::Settings, g: &turbocursa::garage::Garage| {
        turbocursa::pick::Extras {
            music: st.music,
            mph: st.mph,
            keys: st.keys,
            pack: pack_n.get().unwrap_or(0) as u8,
            inverted: pack_inv.get(),
            players: players.get() as u8,
            garage: *g,
            web: false,
            stock,
        }
    };
    let new_pick = |seed: u64,
                    profile: &turbocursa::profile::Profile,
                    session: f32,
                    ex: turbocursa::pick::Extras| {
        Mode::Pick(Box::new(
            turbocursa::pick::PickApp::new(class_i.get(), level_i.get())
                .with_forecast(seed)
                .with_profile(profile.info(session / 60.0))
                .with_extras(ex),
        ))
    };
    // --code TCS1-...: drive a shared stage; --design: build one (Enter drives it, Backspace edits)
    let design = args.iter().any(|a| a == "--design");
    // --showcase [1-12]: a curated stage with a fixed layout (no number: list them)
    let showcase = arg("--showcase")
        .and_then(|n| n.parse::<usize>().ok())
        .and_then(turbocursa::showcase::stage);
    if arg("--showcase").is_some() && showcase.is_none() {
        eprintln!("--showcase takes 1..={}", turbocursa::showcase::COUNT);
    }
    // --word TEXT: the road of a text (a word, a name, a line of verse)
    let word = arg("--word").and_then(|w| turbocursa::share::StageCode::from_text(&w));
    if let Some(c) = &word {
        println!("the road of that text: {}", c.encode());
    } else if arg("--word").is_some() {
        eprintln!("--word needs a text with at least one letter");
    }
    // --descent [SEED]: the zoom stage, a road that shrinks into ever tighter bends
    let descent = args.iter().any(|a| a == "--descent").then(|| {
        let seed = arg("--descent")
            .and_then(|v| v.parse().ok())
            .unwrap_or(2026);
        let c = turbocursa::share::StageCode::descent(seed);
        println!("the Descent: {}", c.encode());
        c
    });
    // --melody "C4 E4 G4 ...": the road of a tune; --atlas X,Y: a tile of the shared world
    let melody = arg("--melody").and_then(|m| {
        let c = turbocursa::partitura::stage_from_melody(&m);
        match &c {
            Some(c) => println!("the road of that tune: {}", c.encode()),
            None => eprintln!("--melody needs at least two notes such as \"C4 E4 G4\""),
        }
        c
    });
    let atlas = args.iter().any(|a| a == "--atlas").then(|| {
        let (x, y) = atlas_arg(&arg("--atlas").unwrap_or_default());
        println!(
            "Living Atlas, tile {x},{y}:\n{}",
            turbocursa::atlas::map(x, y, 3)
        );
        turbocursa::atlas::tile(x, y)
    });
    let mut stage_code: Option<turbocursa::share::StageCode> = word
        .or(melody)
        .or(atlas)
        .or(descent)
        .or(showcase)
        .or_else(|| arg("--code").and_then(|c| turbocursa::share::StageCode::decode(&c)));
    if arg("--code").is_some() && stage_code.is_none() {
        eprintln!("invalid stage code");
    }
    let mut demo = args
        .iter()
        .any(|a| a == "--demo")
        .then(turbocursa::ace::Demo::new);
    // --record FILE (with --code or --showcase): the stage runs at a fixed 1/60 s step exactly as
    // its code describes (no rank scaling, assists, manual gears or photo mode) and the buttons
    // are written to FILE when it ends; `--verify FILE` and `--film FILE` replay them
    let record: Option<std::path::PathBuf> = arg("--record").map(Into::into);
    if record.is_some() && stage_code.is_none() {
        eprintln!("--record needs a stage: add --code CODE, --showcase N or --word TEXT");
        std::process::exit(2);
    }
    let mut rec_run = stage_code.map(turbocursa::run::Run::new);
    let mut rec_acc = 0.0f32;
    let faleza = args.iter().any(|a| a == "--faleza");
    let faleza_path = save_path.with_file_name(".turbocursa_faleza");
    let mut mode = if args.iter().any(|a| a == "--duel") {
        Mode::Duel(Box::new(turbocursa::faleza::Duel::new(seed)))
    } else if faleza {
        let saved = read_small(&faleza_path).ok();
        Mode::Faleza(Box::new(turbocursa::faleza::Faleza::new(
            seed,
            saved.as_deref(),
        )))
    } else if let Some(d) = &demo {
        println!("demo: {} stages", d.total());
        Mode::Single(Box::new(d.current()))
    } else if design {
        Mode::Design(Box::new(turbocursa::design::DesignApp::new(stage_code)))
    } else if let Some(c) = stage_code {
        let mut g = c.game();
        if record.is_none() {
            g.set_rank(rank_now(&profile));
            g.set_access(assist, speed_cap);
            civic.borrow().apply(&mut g);
        }
        Mode::Single(Box::new(g))
    } else if pick_on {
        new_pick(seed, &profile, session, extras_now(&settings, &garage))
    } else {
        make(seed, rank_now(&profile))
    };
    #[cfg(feature = "audio")]
    let audio = native_audio::AudioOut::new(seed);
    let mut fb = vec![0u32; W * H];
    let mut last = Instant::now();
    let mut pad = turbocursa::gamepad::Gamepad::new();
    // only a focus *loss* pauses: a platform that never reports focus must not freeze the game
    let mut was_focused = false;
    while win.is_open() && !quit.get() {
        // Esc pauses a running stage (and resumes it); anywhere else it leaves the game.
        // Losing the window focus pauses too, so a phone call or an alt-tab never costs a run.
        let esc = win.is_key_pressed(Key::Escape, KeyRepeat::No);
        let focused = win.is_active();
        if let (Mode::Single(g), None) = (&mut mode, &demo) {
            let lost_focus = was_focused && !focused && g.state == State::Playing && !g.paused;
            if lost_focus || (esc && (g.state == State::Playing || g.paused)) {
                g.toggle_pause();
            } else if esc {
                break;
            }
        } else if let Mode::Duel(d) = &mut mode {
            let lost = was_focused && !focused && d.running();
            if lost || (esc && (d.running() || d.paused())) {
                d.toggle_pause();
            } else if esc {
                break;
            }
        } else if let Mode::Faleza(f) = &mut mode {
            use turbocursa::faleza::Screen;
            let lost = was_focused && !focused && f.screen == Screen::Run;
            if lost || (esc && matches!(f.screen, Screen::Run | Screen::Paused)) {
                f.toggle_pause();
            } else if esc {
                break;
            }
        } else if esc {
            break;
        }
        was_focused = focused;
        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;
        let ps = pad.poll(dt);
        let dn = |k: Key| win.is_key_down(k);
        let p1 = match (settings.keys, versus) {
            (2, false) => Input {
                left: dn(Key::J) || dn(Key::Left),
                right: dn(Key::L) || dn(Key::Right),
                accel: dn(Key::I) || dn(Key::Up),
                brake: dn(Key::K) || dn(Key::Down),
                turbo: dn(Key::Space),
            },
            (3, false) => Input {
                left: dn(Key::NumPad4) || dn(Key::Left),
                right: dn(Key::NumPad6) || dn(Key::Right),
                accel: dn(Key::NumPad8) || dn(Key::Up),
                brake: dn(Key::NumPad2) || dn(Key::Down),
                turbo: dn(Key::NumPad0) || dn(Key::Space),
            },
            (1, false) => Input {
                left: dn(Key::A) || dn(Key::Q),
                right: dn(Key::D),
                accel: dn(Key::W) || dn(Key::Z),
                brake: dn(Key::S),
                turbo: dn(Key::Space),
            },
            _ => Input {
                left: dn(Key::Left) || (!versus && dn(Key::A)),
                right: dn(Key::Right) || (!versus && dn(Key::D)),
                accel: dn(Key::Up) || (!versus && (dn(Key::W) || dn(Key::Z))),
                brake: dn(Key::Down) || (!versus && dn(Key::S)),
                turbo: dn(Key::Space),
            },
        };
        let p1 = Input {
            left: p1.left || ps.input.left,
            right: p1.right || ps.input.right,
            accel: p1.accel || ps.input.accel,
            brake: p1.brake || ps.input.brake,
            turbo: p1.turbo || ps.input.turbo,
        };
        let p2 = Input {
            left: win.is_key_down(Key::A),
            right: win.is_key_down(Key::D),
            accel: win.is_key_down(Key::W),
            brake: win.is_key_down(Key::S),
            turbo: win.is_key_down(Key::LeftShift),
        };
        let enter = win.is_key_pressed(Key::Enter, KeyRepeat::No) || ps.enter;
        let back = win.is_key_pressed(Key::Backspace, KeyRepeat::No) || ps.back;
        // the demo plays by itself: Enter / Backspace must not start a normal game under the pilot
        let (enter, back) = if demo.is_some() {
            (false, false)
        } else {
            (enter, back)
        };
        if back && design && matches!(mode, Mode::Single(_)) {
            mode = Mode::Design(Box::new(turbocursa::design::DesignApp::new(stage_code)));
        } else if back && pick_on && !design && matches!(mode, Mode::Single(_) | Mode::Versus(_)) {
            mode = new_pick(seed, &profile, session, extras_now(&settings, &garage));
        }
        let mut chosen = false;
        let mut finished_game: Option<GameResult> = None;
        match &mut mode {
            Mode::Pick(p) => {
                if back {
                    p.back();
                }
                for c in typed.borrow_mut().drain(..) {
                    p.type_char(c);
                }
                let ch = p.update(dt, &p1, enter);
                if let Some(raw) = p.take_code() {
                    match turbocursa::codes::parse(&raw) {
                        Some(code) => {
                            match &code {
                                turbocursa::codes::Code::Paint(l) => {
                                    settings.livery = *l;
                                    settings.apply();
                                    let _ = write_atomic(&set_path, settings.encode());
                                }
                                turbocursa::codes::Code::Ghost(g) => import_ghost(g),
                                _ => {}
                            }
                            if let Some(args) = code.launch_args(&raw) {
                                // the stage, the championship and the challenges set up the whole run: start afresh
                                let started = std::env::current_exe().and_then(|exe| {
                                    std::process::Command::new(exe).args(args).spawn()
                                });
                                if started.is_ok() {
                                    quit.set(true);
                                } else {
                                    p.set_note("CODE INVALID");
                                }
                            } else {
                                p.set_note("CODE OK");
                            }
                        }
                        None => p.set_note("CODE INVALID"),
                    }
                }
                if let Some(ex) = p.take_extras() {
                    settings = ex.settings();
                    settings.apply();
                    let _ = write_atomic(&set_path, settings.encode());
                    pack_n.set((ex.pack > 0).then_some(ex.pack as usize));
                    pack_inv.set(ex.inverted);
                    players.set(ex.players as usize);
                    if ex.garage != garage {
                        garage = ex.garage;
                        garage.apply();
                        let _ = write_atomic(&gar_path, garage.encode());
                    }
                }
                if let Some(ch) = ch {
                    equip.set((ch.tyre, ch.setup));
                    class_i.set(ch.class);
                    level_i.set(ch.level);
                    env_i.set((ch.weather, ch.surface));
                    chosen = true;
                }
                p.render(&mut fb);
            }
            Mode::Design(d) => {
                d.update(dt, &p1, enter, back);
                d.render(&mut fb);
                if let Some(c) = d.take_code() {
                    eprintln!("{}", c.encode());
                    stage_code = Some(c);
                    let mut g = c.game();
                    g.set_rank(rank_now(&profile));
                    g.set_access(assist, speed_cap);
                    mode = Mode::Single(Box::new(g));
                }
            }
            Mode::Rally(r) => {
                r.update(dt, &p1, enter, back);
                r.render(&mut fb);
                if r.in_race() {
                    session += dt;
                }
                if let Some(res) = r.take_result() {
                    finished_game = Some(res);
                }
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    a.set(r.audio_params());
                }
            }
            Mode::Duel(d) => {
                d.update(dt, &[p1, p2], enter);
                d.render(&mut fb);
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    let running = d.running();
                    a.set(turbocursa::audio::AudioParams {
                        speed: if running { d.p[0].speed() / 40.0 } else { 0.0 },
                        playing: running,
                        biome: 2,
                        daylight: 0.4,
                        ..Default::default()
                    });
                }
            }
            Mode::Faleza(f) => {
                f.update(dt, &p1, enter);
                f.render(&mut fb);
                if let Some(s) = f.take_save() {
                    let _ = write_atomic(&faleza_path, s);
                }
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    let running = f.screen == turbocursa::faleza::Screen::Run;
                    a.set(turbocursa::audio::AudioParams {
                        speed: if running { f.speed() / 40.0 } else { 0.0 },
                        playing: running,
                        biome: 2,
                        daylight: 0.4,
                        ..Default::default()
                    });
                }
            }
            Mode::Career(c) => {
                c.update(dt, &p1, enter, back);
                c.render(&mut fb);
                if let Some(s) = c.take_save() {
                    let _ = write_atomic(&save_path, s);
                }
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    a.set(c.audio_params());
                }
            }
            Mode::Single(g) => {
                if let (true, Some(c)) =
                    (enter && (g.state != State::Playing || g.paused), stage_code)
                {
                    // a shared stage is retried as it is
                    **g = c.game();
                    if record.is_none() {
                        g.set_rank(rank_now(&profile));
                        g.set_access(assist, speed_cap);
                        civic.borrow().apply(g);
                    }
                    rec_run = Some(turbocursa::run::Run::new(c));
                    rec_acc = 0.0;
                    counted = false;
                } else if enter && (g.state != State::Playing || g.paused) {
                    let was_qualifying = qualify && qual_slot.get().is_none();
                    if was_qualifying {
                        // the timed lap decides the grid slot; the race is on the same stage
                        let secs = if g.state == State::Finished {
                            g.elapsed
                        } else {
                            f32::MAX
                        };
                        let n = pack_n.get().unwrap_or(12);
                        qual_slot.set(Some(turbocursa::pack::slot_for(
                            g.seed,
                            n,
                            secs,
                            g.reference_secs(),
                        )));
                        println!("qualified: grid slot {}", qual_slot.get().unwrap_or(0) + 1);
                    } else {
                        seed += 1;
                    }
                    let (car, lv) = (g.car, g.level);
                    let next_mode = if was_qualifying { gmode } else { g.mode };
                    **g = Game::new_mode(seed, next_mode);
                    g.set_car(car);
                    g.set_level(lv);
                    g.set_env(env_i.get().0, env_i.get().1);
                    g.set_time(time_i);
                    g.set_equipment(
                        tyre_of(equip.get().0),
                        turbocursa::env::Setup::from_index(equip.get().1),
                    );
                    g.set_rank(rank_now(&profile));
                    g.set_access(assist, speed_cap);
                    g.set_echo(echo_on);
                    civic.borrow().apply(g);
                    load_ghost(g);
                    g.set_pack(pack_cfg());
                    counted = false;
                }
                let recording = record.is_some();
                if !recording && win.is_key_pressed(Key::P, KeyRepeat::No) {
                    g.photo_toggle();
                }
                if win.is_key_pressed(Key::H, KeyRepeat::No) {
                    g.photo_hud_toggle();
                }
                if recording {
                    // gears stay automatic so the buttons alone describe the run
                } else if win.is_key_pressed(Key::E, KeyRepeat::No) || ps.gear_up {
                    g.shift_up();
                }
                if !recording && (win.is_key_pressed(Key::Q, KeyRepeat::No) || ps.gear_down) {
                    g.shift_down();
                }
                if !recording && (win.is_key_pressed(Key::T, KeyRepeat::No) || ps.manual) {
                    g.toggle_manual();
                }
                let p1 = if let Some(d) = demo.as_mut() {
                    let (i, next) = d.step(g, dt);
                    if let Some(n) = next {
                        **g = n;
                        println!("demo: stage {}/{}", d.idx % d.total() + 1, d.total());
                    }
                    i
                } else {
                    p1
                };
                if let (true, Some(run)) = (recording, rec_run.as_mut()) {
                    if !g.paused {
                        rec_acc += dt.min(0.1);
                    }
                    while rec_acc >= turbocursa::run::DT && g.state == State::Playing && !g.paused {
                        rec_acc -= turbocursa::run::DT;
                        g.update(turbocursa::run::DT, &p1);
                        run.push(&p1);
                    }
                } else {
                    g.update(dt, &p1);
                }
                let bi = g.mode.index() as usize % 16;
                if g.state == State::Playing {
                    run_prev = best[bi];
                    session += dt;
                } else if !counted && demo.is_none() {
                    if g.state == State::Finished && g.score > best[bi] {
                        best[bi] = g.score;
                        let line: Vec<String> = best.iter().map(u32::to_string).collect();
                        let _ = write_atomic(&best_path, line.join(" "));
                    }
                    // (a demo run is never recorded: no XP, coins, records or ghosts)
                    counted = true;
                    finished_game = Some(GameResult::from_game(g));
                    last_score = Some((g.score, g.elapsed));
                    save_ghost(g);
                    // the cities remember this run (never a recorded one: those start from nothing)
                    if record.is_none() && civic.borrow_mut().absorb(g) {
                        let _ = write_atomic(&civic_path, civic.borrow().encode());
                    }
                    if let (Some(f), Some(run)) = (&record, &rec_run) {
                        match write_atomic(f, run.encode()) {
                            Ok(()) => {
                                println!("run recorded: {} (check it with --verify)", f.display())
                            }
                            Err(e) => eprintln!("could not write {}: {e}", f.display()),
                        }
                    }
                }
                turbocursa::access::set_prev_best(if demo.is_some() { 0 } else { run_prev });
                render::render(g, &mut fb);
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    a.set(g.audio_params());
                }
            }
            Mode::Multi(m) => {
                if enter && m.is_over() {
                    seed += 1;
                    let rk = rank_now(&profile);
                    if let Mode::Multi(nm) = make(seed, rk) {
                        *m = nm;
                    }
                }
                let key = |ks: [Key; 5]| Input {
                    left: dn(ks[0]),
                    right: dn(ks[1]),
                    accel: dn(ks[2]),
                    brake: dn(ks[3]),
                    turbo: dn(ks[4]),
                };
                let inputs = [
                    key([Key::Left, Key::Right, Key::Up, Key::Down, Key::Space]),
                    key([Key::A, Key::D, Key::W, Key::S, Key::LeftShift]),
                    key([Key::J, Key::L, Key::I, Key::K, Key::U]),
                    key([
                        Key::NumPad4,
                        Key::NumPad6,
                        Key::NumPad8,
                        Key::NumPad2,
                        Key::NumPad0,
                    ]),
                ];
                m.update(dt, &inputs);
                m.render(&mut fb);
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    a.set(m.p[0].audio_params());
                }
            }
            Mode::Versus(v) => {
                if enter && v.is_over() {
                    seed += 1;
                    let cpu_now = v.cpu;
                    **v = if cpu_now {
                        Versus::new_cpu(seed)
                    } else {
                        Versus::new(seed)
                    };
                    v.set_cars(car1(seed), car2(seed));
                    v.set_level(level());
                    v.set_env(env_i.get().0, env_i.get().1);
                    v.set_time(time_i);
                    v.set_equipment(
                        tyre_of(equip.get().0),
                        turbocursa::env::Setup::from_index(equip.get().1),
                    );
                    v.set_rank(rank_now(&profile));
                    v.set_access(assist, speed_cap);
                }
                v.update(dt, &[p1, p2]);
                v.render(&mut fb);
                #[cfg(feature = "audio")]
                if let Some(a) = &audio {
                    a.set(v.p[0].audio_params());
                }
            }
        }
        if let Some(r) = finished_game {
            let today = turbocursa::profile::today();
            let gain = profile.record(&r, today);
            if !stock {
                let c = garage.earn(&r);
                match &mut mode {
                    Mode::Single(g) => g.coins_earned = c,
                    Mode::Rally(r) => r.add_coins(c),
                    _ => {}
                }
                if c > 0 {
                    println!("+{c} coins (total {})", garage.coins);
                    let _ = write_atomic(&gar_path, garage.encode());
                }
            }
            let mut daily_msg = String::new();
            if let (Some(d), Some((score, secs)), true) = (daily_cfg, last_score, weekly_on) {
                let code = turbocursa::daily::weekly_code(
                    turbocursa::daily::week_of(today),
                    score,
                    secs,
                    r.finished,
                );
                daily_msg = format!("  WEEKLY {code}");
                println!("weekly result: {code}");
                let _ = d;
            } else if let (Some(d), Some((score, secs))) = (daily_cfg, last_score) {
                if let Some((code, bonus)) = profile.record_daily(d.day, score, secs, r.finished) {
                    daily_msg = format!("  DAILY +{bonus} XP {code}");
                    println!("daily result: {code}");
                } else {
                    daily_msg = "  (daily: practice run)".into();
                }
            }
            let _ = write_atomic(&prof_path, profile.encode());
            win.set_title(&format!(
                "TURBOCURSA  +{} XP  rank {}{}{}{}",
                gain.xp,
                profile.rank(),
                if gain.ranks_up > 0 { "  RANK UP!" } else { "" },
                if gain.badges_new != 0 {
                    format!("  *{}*", turbocursa::badges::names_of(gain.badges_new))
                } else {
                    String::new()
                },
                daily_msg
            ));
        }
        if chosen {
            if profile.advice(session / 60.0) == turbocursa::profile::Advice::Break {
                session = 0.0; // the reminder was shown on the pick screen
            }
            mode = make(seed, rank_now(&profile));
        }
        turbocursa::access::apply(&mut fb);
        let typing_code = matches!(&mode, Mode::Pick(p) if p.is_typing());
        if !typing_code && win.is_key_pressed(Key::C, KeyRepeat::No) {
            let name = format!("turbocursa_photo_{}.png", photo_n);
            photo_n += 1;
            match write_atomic(&name, turbocursa::png::encode(&fb, W, H)) {
                Ok(()) => win.set_title(&format!("TURBOCURSA  saved {name}")),
                Err(e) => win.set_title(&format!("TURBOCURSA  photo failed: {e}")),
            }
        }
        if let Some(r) = res {
            let (fw, fh) = r.frame();
            hd_up.run(&fb, &mut hd_buf);
            win.update_with_buffer(&hd_buf, fw, fh).unwrap();
        } else {
            win.update_with_buffer(&fb, W, H).unwrap();
        }
    }
}
