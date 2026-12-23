use turbocursa::faleza::Faleza;
use turbocursa::game::Input;
use turbocursa::{png, H, W};

fn main() {
    turbocursa::i18n::set_lang(turbocursa::i18n::Lang::Ro);
    let mut f = Faleza::new(11, Some("FZ1;1840;130;1;1;1"));
    let mut fb = vec![0u32; W * H];
    let shot = |f: &Faleza, fb: &mut Vec<u32>, n: &str| {
        f.render(fb);
        std::fs::write(n, png::encode(fb, W, H)).unwrap();
    };
    shot(&f, &mut fb, "faleza_menu.png");
    f.start();
    for _ in 0..45 {
        f.update(1.0 / 60.0, &Input::default(), false);
    }
    shot(&f, &mut fb, "faleza_run.png");
    // a busier moment, further on and at night
    f.start();
    f.dist = 900.0;
    f.things.clear();
    use turbocursa::faleza::{Kind, Thing};
    let d = f.dist;
    for (z, lane, kind) in [
        (9.0, -1, Kind::Van),
        (13.0, 0, Kind::Line),
        (7.0, 1, Kind::Barrier),
        (4.0, 0, Kind::Shell),
        (6.0, 0, Kind::Shell),
        (22.0, 1, Kind::Ramp),
        (18.0, -1, Kind::Magnet),
    ] {
        f.things.push(Thing {
            z: d + z,
            lane,
            kind,
        });
    }
    f.shield = true;
    shot(&f, &mut fb, "faleza_night.png");
    let t = std::time::Instant::now();
    for _ in 0..100 {
        f.render(&mut fb);
    }
    println!("frame {:.1} ms", t.elapsed().as_secs_f64() * 10.0);
}
