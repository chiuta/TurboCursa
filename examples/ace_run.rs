//! Lets the built-in AI pilot drive a showcase stage and prints the recorded run code.
//!   cargo run --release --example ace_run -- [stage 1-12] > run.tcr
use turbocursa::game::State;
use turbocursa::run::{Run, DT, MAX_STEPS};

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(1);
    let stage = turbocursa::showcase::stage(n).expect("stage 1-12");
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
