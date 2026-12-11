//! Lets the built-in AI pilot drive a showcase stage and prints the recorded run code.
//!   cargo run --release --example ace_run -- [stage 1-12] > run.tcr
use turbocursa::game::State;
use turbocursa::run::{Run, DT, MAX_STEPS};

fn main() {
    let a = std::env::args().nth(1).unwrap_or_default();
    let stage = if a == "descent" {
        turbocursa::share::StageCode::descent(2026)
    } else {
        turbocursa::showcase::stage(a.parse().unwrap_or(1)).expect("stage 1-12 or 'descent'")
    };
    let mut run = Run::new(stage);
    let mut g = run.game();
    let mut ace = turbocursa::ace::Ace::new();
    while g.state == State::Playing && run.steps.len() < MAX_STEPS {
        let i = ace.input(&g);
        g.update(DT, &i);
        run.push(&i);
    }
    eprintln!("{:?} after {:.1} s, score {}", g.state, g.elapsed, g.score);
    println!("{}", run.encode());
}
