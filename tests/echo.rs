use turbocursa::game::*;

fn lap(g: &mut Game, _inp: &Input) {
    let l = g.lap;
    let mut ace = turbocursa::ace::Ace::new();
    for _ in 0..60 * 600 {
        let i = ace.input(g);
        g.update(1.0 / 60.0, &i);
        if g.lap != l || g.state != State::Playing {
            return;
        }
    }
    panic!("lap never ended");
}

#[test]
fn past_laps_come_back_as_traffic_up_to_three() {
    let mut g = Game::new_mode(77, Mode::Endless);
    g.set_level(Difficulty::from_index(0));
    g.set_echo(true);
    g.time = 1e6;
    let go = Input {
        accel: true,
        ..Default::default()
    };
    assert_eq!(g.echo_count(), 0);
    for want in [1usize, 2, 3] {
        lap(&mut g, &go);
        assert_eq!(g.state, State::Playing);
        assert_eq!(g.echo_count(), want);
    }
    // the echoes are ordinary solid cars ahead of the player, each further than the next
    let n = g.cars.len();
    for _ in 0..120 {
        g.update(1.0 / 60.0, &Input::default());
    }
    let z: Vec<f32> = g.cars[n - 3..].iter().map(|c| c.z).collect();
    assert!(z[0] < z[1] && z[1] < z[2], "{z:?}");
    assert!(g.cars[n - 3..]
        .iter()
        .all(|c| c.z.is_finite() && c.x.abs() <= 2.7));
}

#[test]
fn echo_is_off_by_default_and_only_acts_in_endless() {
    let go = Input {
        accel: true,
        ..Default::default()
    };
    let mut g = Game::new_mode(77, Mode::Endless);
    g.time = 1e6;
    lap(&mut g, &go);
    assert_eq!(g.echo_count(), 0);
    let mut z = Game::new_mode(77, Mode::Zen);
    z.set_echo(true);
    lap(&mut z, &go);
    assert_eq!(z.echo_count(), 0);
}
