use turbocursa::share::StageCode;
use turbocursa::showcase;

#[test]
fn twelve_stages_round_trip_and_are_distinct() {
    let mut seen = std::collections::HashSet::new();
    for n in 1..=showcase::COUNT {
        let c = showcase::stage(n).expect("stage");
        let code = c.encode();
        assert_eq!(StageCode::decode(&code), Some(c), "stage {n}");
        assert!(seen.insert(code), "stage {n} repeats another code");
    }
    assert!(showcase::stage(0).is_none() && showcase::stage(showcase::COUNT + 1).is_none());
}

#[test]
fn stages_build_and_run() {
    for n in 1..=showcase::COUNT {
        let mut g = showcase::stage(n).unwrap().game();
        for _ in 0..90 {
            g.update(
                1.0 / 30.0,
                &turbocursa::game::Input {
                    accel: true,
                    ..Default::default()
                },
            );
        }
        assert!(g.track.segs.len() > 100, "stage {n} has a road");
    }
}

#[test]
fn the_web_page_lists_the_same_twelve_codes() {
    let page = std::fs::read_to_string("web/index.template.html").unwrap();
    for (i, code) in turbocursa::showcase::codes().iter().enumerate() {
        assert!(
            page.contains(code.as_str()),
            "web page lacks showcase {}",
            i + 1
        );
    }
}

#[test]
fn the_road_of_a_text_is_stable_readable_and_ignores_case_and_accents() {
    use turbocursa::share::StageCode;
    let a = StageCode::from_text("Ecoul Stringurilor").unwrap();
    assert_eq!(Some(a), StageCode::from_text("  ecoul—STRINGURILOR!! "));
    assert_eq!(StageCode::from_text("Țară"), StageCode::from_text("tara"));
    assert_eq!(StageCode::decode(&a.encode()), Some(a));
    assert!(StageCode::from_text("123 ?!").is_none() && StageCode::from_text("").is_none());
    // vowel-rich text rolls more than a consonant cluster; long text gives a long road
    let open = StageCode::from_text("aeiou oaie").unwrap();
    let closed = StageCode::from_text("strnd").unwrap();
    assert!(open.layout.hills > closed.layout.hills);
    assert_eq!(closed.layout.length, 0);
    assert_eq!(
        StageCode::from_text(&"drum lung ".repeat(5))
            .unwrap()
            .layout
            .length,
        2
    );
    // different texts, different roads; every one builds and runs
    let mut seen = std::collections::HashSet::new();
    for t in [
        "a",
        "Ana",
        "București",
        "Zöldség",
        "São Paulo",
        "x",
        "Ω",
        "日本",
        &"z".repeat(500),
    ] {
        let c = StageCode::from_text(t).unwrap();
        seen.insert(c.encode());
        let mut g = c.game();
        for _ in 0..30 {
            g.update(
                1.0 / 30.0,
                &turbocursa::game::Input {
                    accel: true,
                    ..Default::default()
                },
            );
        }
    }
    assert!(seen.len() >= 8);
}
