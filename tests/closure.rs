use nietslov::closure::{Explorer, Probe, Reading};

// Independent finite control. Enumerate all intersection-closed families
// containing the full set, then tabulate their least supersets.
fn closures() -> Vec<[u64; 8]> {
    let mut models = vec![];
    for family in 128u16..256 {
        let fixed: Vec<u64> = (0..8).filter(|i| family & (1 << i) != 0).collect();
        if fixed
            .iter()
            .all(|i| fixed.iter().all(|j| fixed.contains(&(i & j))))
        {
            models.push(std::array::from_fn(|seed| {
                fixed
                    .iter()
                    .filter(|&&x| seed as u64 & !x == 0)
                    .fold(7, |a, x| a & x)
            }));
        }
    }
    models
}

#[test]
fn sharp_for_every_consistent_three_site_history() {
    let models = closures();
    assert_eq!(models.len(), 61);
    for actual in &models {
        for observed in 0..128 {
            let mut explorer = Explorer::new(3).unwrap();
            let mut possible = models.clone();
            for (i, &response) in actual.iter().enumerate() {
                if observed & (1 << i) != 0 {
                    explorer.observe(i as u64, response).unwrap();
                    possible.retain(|m| m[i] == response);
                }
            }
            let mut least = [0; 8];
            let mut greatest = [0; 8];
            for i in 0..8 {
                let b = explorer.bounds(i as u64).unwrap();
                least[i] = b.lower;
                greatest[i] = b.upper;
                for m in &possible {
                    assert_eq!(b.lower & !m[i], 0);
                    assert_eq!(m[i] & !b.upper, 0);
                }
                for answer in 0..8 {
                    assert_eq!(
                        explorer.clone().observe(i as u64, answer).is_ok(),
                        possible.iter().any(|m| m[i] == answer)
                    );
                }
            }
            assert!(possible.contains(&least) && possible.contains(&greatest));
            match explorer.next_probe(1024) {
                Probe::Ask(seed) => {
                    let i = seed as usize;
                    assert_eq!(least[i], seed);
                    assert_ne!(least[i], greatest[i]);
                }
                Probe::Complete => assert_eq!(possible.len(), 1),
                Probe::Exhausted => panic!("unexpected search exhaustion"),
            }
        }
    }
}

#[test]
fn contradictory_probes_leave_the_model_intact() {
    let mut e = Explorer::new(4).unwrap();
    e.observe(0b0110, 0b1110).unwrap();
    e.observe(0b0001, 0b0011).unwrap();
    let before = e.bounds(0b0101).unwrap();
    assert_eq!(before.lower, 0b1111);
    assert_eq!(before.reading, Reading::Excluded);
    for (a, b) in [(7, 7), (1, 7), (2, 1), (16, 16), (0, 16)] {
        assert!(e.observe(a, b).is_err());
    }
    assert_eq!(e.bounds(0b0101).unwrap(), before);
    assert!(e.bounds(16).is_err());
    assert_eq!(e.bounds(3).unwrap().reading, Reading::Forced);
    assert_eq!(e.bounds(2).unwrap().reading, Reading::Forced);
    assert_eq!(e.bounds(4).unwrap().reading, Reading::Undetermined);
}

#[test]
fn identity_on_64_sites_needs_only_64_probes() {
    assert!(Explorer::new(0).is_err());
    assert!(Explorer::new(65).is_err());
    let mut e = Explorer::new(64).unwrap();
    assert_eq!(e.next_probe(0), Probe::Exhausted);
    for _ in 0..64 {
        let Probe::Ask(seed) = e.next_probe(64) else {
            panic!("expected a probe")
        };
        e.observe(seed, seed).unwrap();
    }
    assert_eq!(e.next_probe(64), Probe::Complete);
    assert_eq!(e.bounds(1 << 63).unwrap().reading, Reading::Forced);
}

#[test]
fn same_singletons_can_hide_a_joint_implication() {
    let mut model = Explorer::new(3).unwrap();
    // Every proper subset except {0,1} settles to itself in both worlds.
    for seed in [1, 2, 4, 5, 6] {
        model.observe(seed, seed).unwrap();
    }
    let b = model.bounds(3).unwrap();
    assert_eq!((b.lower, b.upper, b.reading), (3, 7, Reading::Undetermined));
    assert_eq!(model.next_probe(32), Probe::Ask(3));
    for (response, reading) in [(3, Reading::Forced), (7, Reading::Excluded)] {
        let mut world = model.clone();
        world.observe(3, response).unwrap();
        assert_eq!(world.bounds(3).unwrap().reading, reading);
        assert_eq!(world.next_probe(32), Probe::Complete);
    }
}

#[test]
fn one_trigger_suffices_for_all_sites() {
    // Every nonempty seed closes to the full domain. Asking only large
    // seeds could require every proper subset before learning the rule.
    let mut model = Explorer::new(64).unwrap();
    let mut probes = 0;
    loop {
        match model.next_probe(4096) {
            Probe::Ask(seed) => {
                probes += 1;
                assert!(probes <= 128);
                model
                    .observe(seed, if seed == 0 { 0 } else { u64::MAX })
                    .unwrap();
            }
            Probe::Complete => break,
            Probe::Exhausted => panic!("search exhausted after {probes} probes"),
        }
    }
}

#[test]
fn one_bit_of_output_can_realize_every_three_site_closure() {
    use nietslov::{finite::Machine, history::History};
    for model in closures() {
        let fixed: Vec<_> = (0..8).filter(|&i| model[i] == i as u64).collect();
        let m = Machine {
            start: 0,
            next: (0..8)
                .map(|x| (0..3).map(|i| x | (1 << i)).collect())
                .collect(),
            out: (0..8)
                .map(|x| fixed.iter().filter(|&&y| x & !y == 0).count() % 2)
                .collect(),
        };
        let h = History::new(&m).unwrap();
        assert_eq!(h.set_actions(), [0, 1, 2]);
        for (x, expected) in model.iter().enumerate() {
            let word: Vec<_> = (0..3).filter(|i| x & (1 << i) != 0).collect();
            let found = h
                .record(&word)
                .unwrap()
                .closed
                .iter()
                .fold(0u64, |set, i| set | (1 << i));
            assert_eq!(found, *expected);
        }
    }
}
