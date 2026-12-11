use turbocursa::board::*;
use turbocursa::run::Run;

fn read(p: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/leaderboard/runs/{p}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn committed_runs_replay_to_the_same_numbers_everywhere() {
    // Golden values: if a CPU, compiler or OS changed the physics, this fails in CI.
    for (f, secs, score) in [
        ("ace-showcase-1.tcr", 114.627, 45836),
        ("ace-showcase-2.tcr", 129.896, 69875),
        ("ace-descent.tcr", 45.9, 51031),
    ] {
        let e = parse_entry(&read(f)).unwrap();
        assert!(e.outcome.finished, "{f}");
        assert!(
            (e.outcome.secs - secs).abs() < 0.06,
            "{f}: {}",
            e.outcome.secs
        );
        assert_eq!(e.outcome.score, score, "{f}");
    }
}

#[test]
fn tampered_or_unfinished_runs_are_rejected() {
    let t = read("ace-showcase-1.tcr");
    let code = t.lines().next().unwrap();
    // flip a character in the body: the checksum must refuse it
    let mut b = code.as_bytes().to_vec();
    let i = b.len() - 12;
    b[i] = if b[i] == b'A' { b'B' } else { b'A' };
    assert!(parse_entry(std::str::from_utf8(&b).unwrap()).is_none());
    // a run cut short never finishes, so the board drops it
    let mut run = Run::decode(code).unwrap();
    run.steps.truncate(600);
    let e = parse_entry(&run.encode()).unwrap();
    assert!(!e.outcome.finished);
    assert!(rank(vec![e]).is_empty());
}

#[test]
fn board_ranks_by_replayed_time_and_names_are_cleaned() {
    let a = parse_entry(&read("ace-showcase-1.tcr")).unwrap();
    let mut b = a.clone();
    b.name = "<b>x</b>".into();
    b.outcome.secs += 5.0;
    let r = rank(vec![b.clone(), a.clone()]);
    assert_eq!(r[0].name, "AI Ace");
    assert_eq!(clean_name("<b>x</b>"), "bxb");
    assert_eq!(clean_name("   "), "anonymous");
    assert!(markdown(&r).contains("| 1 | AI Ace |"));
}

#[test]
fn letters_round_trip_and_judge_answers() {
    let a = parse_entry(&read("ace-showcase-1.tcr")).unwrap();
    let l = letter_make("Alexio", &a.run);
    let o = letter_open(&l).unwrap();
    assert_eq!(o.name, "Alexio");
    assert_eq!(o.outcome.secs, a.outcome.secs);
    assert_eq!(letter_answer(&o, &a.run), Verdict::Lost(0.0));
    let other = parse_entry(&read("ace-showcase-2.tcr")).unwrap();
    assert_eq!(letter_answer(&o, &other.run), Verdict::WrongStage);
    let mut cut = a.run.clone();
    cut.steps.truncate(300);
    assert_eq!(letter_answer(&o, &cut), Verdict::NotFinished);
    assert!(letter_open("TCL1;x;nonsense").is_none());
    assert!(letter_open("hello").is_none());
}
