use turbocursa::codriver::*;
use turbocursa::i18n::{Lang, LANGS};
use turbocursa::run::Run;
use turbocursa::school;

fn run(n: usize) -> Run {
    let t = std::fs::read_to_string(format!(
        "{}/leaderboard/runs/ace-showcase-{n}.tcr",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    Run::decode(t.lines().next().unwrap()).unwrap()
}

#[test]
fn severity_runs_from_hairpin_to_flat_out() {
    assert_eq!(severity(6.0), 1);
    assert_eq!(severity(-4.0), 2);
    assert_eq!(severity(2.5), 4);
    assert_eq!(severity(1.2), 6);
}

#[test]
fn every_bend_is_called_once_in_order_and_in_every_language() {
    let r = run(1);
    let mut cd = CoDriver::new();
    let mut calls: Vec<Call> = Vec::new();
    r.replay_with(|gg, _| {
        if let Some(c) = cd.next(gg) {
            calls.push(c);
        }
    });
    assert!(calls.len() >= 5, "only {} calls", calls.len());
    // each bend is announced at its own start: two calls are never inside the same bend
    assert!(
        calls.windows(2).all(|w| w[1].at >= w[0].at + 10),
        "a bend was called twice"
    );
    for c in &calls {
        for (l, _, _) in LANGS.iter() {
            let s = say(*l, c);
            assert!(!s.is_empty() && !s.contains('{'));
        }
    }
    assert_eq!(
        say(
            Lang::Ro,
            &Call {
                at: 0,
                right: true,
                sev: 3,
                long: true,
                tightens: true
            }
        ),
        "dreapta 3 lung, se strânge"
    );
    assert_eq!(
        say(
            Lang::En,
            &Call {
                at: 0,
                right: false,
                sev: 1,
                long: false,
                tightens: false
            }
        ),
        "hairpin left"
    );
}

#[test]
fn ear_cue_points_at_the_road_and_warns_at_the_edge() {
    let r = run(1);
    let mut g = r.game();
    g.x = 0.5;
    let c = turbocursa::ear::cue(&g);
    assert!(c.pan < 0.0, "car right of centre: road is to the left");
    assert_eq!(c.edge, 0.0);
    g.x = -1.1;
    let c = turbocursa::ear::cue(&g);
    assert!(c.pan > 0.0 && c.edge == 1.0);
    g.speed = 12000.0;
    assert!(turbocursa::ear::cue(&g).hz > 500.0);
}

#[test]
fn lessons_grade_by_how_you_drove_and_refuse_the_wrong_stage() {
    for i in 0..4 {
        assert!(!school::title(Lang::De, i).is_empty() && !school::tip(Lang::Hu, i).is_empty());
    }
    let g = school::grade(0, &run(1)).unwrap();
    assert!(g.finished && g.pass && g.value <= 3.0);
    assert!(
        school::grade(1, &run(1)).is_none(),
        "run 1 is not on lesson 2's stage"
    );
    // a run cut short never passes, however clean
    let mut cut = run(1);
    cut.steps.truncate(500);
    assert!(!school::grade(0, &cut).unwrap().pass);
    assert!(school::grade(9, &run(1)).is_none());
}

#[test]
fn the_descent_zooms_in_and_can_be_driven_replayed_and_shared() {
    use turbocursa::share::StageCode;
    let c = StageCode::descent(7);
    assert_eq!(
        StageCode::decode(&c.encode()).unwrap(),
        c,
        "survives the text code"
    );
    let g = c.game();
    let curves: Vec<f32> = g.track.segs.iter().take(2200).map(|s| s.curve).collect();
    let signs: Vec<f32> = curves
        .iter()
        .filter(|c| c.abs() > 1.0)
        .map(|c| c.signum())
        .collect();
    let flips = signs.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(flips >= 3, "the bends must alternate: {flips}");
    assert!(
        curves.iter().fold(0.0f32, |a, c| a.max(c.abs())) > 4.0,
        "the road never tightens"
    );
    // a hostile code with a longer length is clamped, not trusted
    let mut bad = c;
    bad.layout.length = 200;
    assert_eq!(bad.sanitized().layout.length, 3);
    assert_eq!(g.track.segs.len(), c.game().track.segs.len());
}
