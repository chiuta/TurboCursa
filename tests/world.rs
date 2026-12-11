use turbocursa::atlas;
use turbocursa::partitura::*;
use turbocursa::share::StageCode;

#[test]
fn notes_parse_strictly() {
    assert_eq!(parse_note("C4"), Some(60));
    assert_eq!(parse_note("A4"), Some(69));
    assert_eq!(parse_note("F#3"), Some(54));
    assert_eq!(parse_note("Bb5"), Some(82));
    for bad in ["", "H4", "C", "C10", "C#", "4C", "Cx4", "C-1"] {
        assert_eq!(parse_note(bad), None, "{bad}");
    }
    assert_eq!(parse_melody("C4 E4, G4; zzz C5"), vec![60, 64, 67, 72]);
    assert!(parse_melody(&"C4 ".repeat(5000)).len() <= 400);
}

#[test]
fn a_tune_gives_one_stable_road_and_different_tunes_differ() {
    let a = stage_from_melody("C4 E4 G4 E4 C4 G3 C4").unwrap();
    assert_eq!(a, stage_from_melody("C4 E4 G4 E4 C4 G3 C4").unwrap());
    assert_eq!(StageCode::decode(&a.encode()).unwrap(), a);
    let b = stage_from_melody("C4 B3 A3 G3 F3 E3 D3").unwrap();
    assert_ne!(a.encode(), b.encode());
    assert!(stage_from_melody("C4").is_none());
    assert!(stage_from_melody("hello world").is_none());
}

#[test]
fn the_road_becomes_a_melody_and_a_valid_midi_file() {
    let g = atlas::tile(3, -2).game();
    let n = road_notes(&g.track, 64);
    assert!(n.len() >= 32 && n.len() <= 64);
    assert!(n.iter().all(|x| (46..=74).contains(x)));
    assert!(
        n.iter().any(|x| *x != 60),
        "a road with bends is not one note"
    );
    let m = midi(&n);
    assert_eq!(&m[..4], b"MThd");
    assert_eq!(&m[14..18], b"MTrk");
    let len = u32::from_be_bytes([m[18], m[19], m[20], m[21]]) as usize;
    assert_eq!(m.len(), 22 + len);
    assert_eq!(&m[m.len() - 3..], &[0xFF, 0x2F, 0]);
}

#[test]
fn the_atlas_is_the_same_for_everyone_and_neighbours_share_land() {
    assert_eq!(atlas::tile(5, 9), atlas::tile(5, 9));
    assert_ne!(atlas::tile(5, 9).encode(), atlas::tile(6, 9).encode());
    // negative and absurd coordinates are fine
    for (x, y) in [(-1, -1), (i32::MIN, i32::MAX), (0, 0), (12345, -54321)] {
        let c = atlas::tile(x, y);
        assert_eq!(StageCode::decode(&c.encode()).unwrap(), c);
        let _ = c.game();
    }
    // a tile's east landscape is its east neighbour's first one: the land is continuous
    for (x, y) in [(0, 0), (4, -7), (-3, 11)] {
        assert_eq!(
            atlas::tile(x, y).layout.biomes[1],
            atlas::tile(x + 1, y).layout.biomes[0]
        );
        assert_eq!(
            atlas::tile(x, y).layout.biomes[3],
            atlas::tile(x, y + 1).layout.biomes[0]
        );
    }
    // regions: most neighbours share a landscape (smooth noise), unlike random tiles
    let same = (0..200)
        .filter(|i| atlas::biome(*i, 0) == atlas::biome(*i + 1, 0))
        .count();
    assert!(same > 100, "{same}/200 neighbours alike");
    let m = atlas::map(0, 0, 2);
    assert_eq!(m.lines().count(), 5);
    assert_eq!(m.chars().filter(|c| c.is_uppercase()).count(), 1);
}
