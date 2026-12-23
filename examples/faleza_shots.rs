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
}
