use power_of_troy::*;
use std::rc::Rc;

fn human() -> Human {
    Human {
        own_power: None,
        influenced_by: None,
    }
}

fn effect(power: &Option<Rc<Power>>) -> Option<&str> {
    power.as_ref().map(|power| power.effect.as_str())
}

#[test]
fn task_1_manifest_a_power() {
    let mut eleven = human();
    manifest_power(&mut eleven, "psychokinesis");
    assert_eq!(effect(&eleven.own_power), Some("psychokinesis"));
    assert_eq!(effect(&eleven.influenced_by), None);
}

#[test]
#[ignore]
fn task_1_replace_a_power() {
    let mut eleven = human();
    manifest_power(&mut eleven, "psychokinesis");
    manifest_power(&mut eleven, "healing");
    assert_eq!(effect(&eleven.own_power), Some("healing"));
}

#[test]
#[ignore]
fn task_2_use_a_power() {
    let mut pamela = human();
    let mut werner = human();
    manifest_power(&mut pamela, "control pheromones");
    use_power(&pamela, &mut werner);
    assert_eq!(effect(&werner.influenced_by), Some("control pheromones"));
    assert_eq!(effect(&werner.own_power), None);
    assert_eq!(effect(&pamela.own_power), Some("control pheromones"));
}

#[test]
#[ignore]
fn task_2_power_is_shared_and_not_copied() {
    let mut pamela = human();
    let mut werner = human();
    manifest_power(&mut pamela, "control pheromones");
    use_power(&pamela, &mut werner);
    assert!(Rc::ptr_eq(
        pamela.own_power.as_ref().unwrap(),
        werner.influenced_by.as_ref().unwrap()
    ));
}

#[test]
#[ignore]
fn task_2_influence_stays_without_the_caster() {
    let mut werner = human();
    {
        let mut pamela = human();
        manifest_power(&mut pamela, "control pheromones");
        use_power(&pamela, &mut werner);
    }
    assert_eq!(effect(&werner.influenced_by), Some("control pheromones"));
}

#[test]
#[ignore]
fn task_2_caster_without_a_power() {
    let mut pamela = human();
    let mut werner = human();
    manifest_power(&mut pamela, "control pheromones");
    use_power(&pamela, &mut werner);
    use_power(&human(), &mut werner);
    assert_eq!(effect(&werner.influenced_by), Some("control pheromones"));
}

#[test]
#[ignore]
fn task_3_intensity_without_a_power() {
    assert_eq!(power_intensity(&human()), 0);
}

#[test]
#[ignore]
fn task_3_intensity_grows_and_shrinks() {
    let mut pamela = human();
    manifest_power(&mut pamela, "control pheromones");
    assert_eq!(power_intensity(&pamela), 1);
    let mut targets = [human(), human(), human()];
    for target in &mut targets {
        use_power(&pamela, target);
    }
    assert_eq!(power_intensity(&pamela), 4);
    assert_eq!(power_intensity(&pamela), 4);
    targets[0].influenced_by = None;
    assert_eq!(power_intensity(&pamela), 3);
}

#[test]
#[ignore]
fn task_4_no_influence_at_all() {
    assert!(!same_influence(&human(), &human()));
}

#[test]
#[ignore]
fn task_4_same_influence() {
    let mut pamela = human();
    let (mut werner, mut selina) = (human(), human());
    manifest_power(&mut pamela, "control pheromones");
    use_power(&pamela, &mut werner);
    use_power(&pamela, &mut selina);
    assert!(same_influence(&werner, &selina));
}

#[test]
#[ignore]
fn task_4_equal_powers_are_not_the_same() {
    let (mut pamela, mut eleven) = (human(), human());
    let (mut werner, mut selina) = (human(), human());
    manifest_power(&mut pamela, "hypnosis");
    manifest_power(&mut eleven, "hypnosis");
    use_power(&pamela, &mut werner);
    use_power(&eleven, &mut selina);
    assert!(!same_influence(&werner, &selina));
}

#[test]
#[ignore]
fn task_5_watch_a_human_without_a_power() {
    assert!(watch_power(&human()).is_none());
}

#[test]
#[ignore]
fn task_5_watching_does_not_count() {
    let mut eleven = human();
    manifest_power(&mut eleven, "psychokinesis");
    let watched = watch_power(&eleven).unwrap();
    assert_eq!(watched.strong_count(), 1);
    assert_eq!(watched.weak_count(), 1);
}

#[test]
#[ignore]
fn task_6_see_a_power() {
    let power = Rc::new(Power {
        effect: "psychokinesis".to_string(),
    });
    let watched = Rc::downgrade(&power);
    assert_eq!(look_into_crystal(&watched), "I see psychokinesis.");
}

#[test]
#[ignore]
fn task_6_see_a_power_that_is_gone() {
    let power = Rc::new(Power {
        effect: "psychokinesis".to_string(),
    });
    let watched = Rc::downgrade(&power);
    drop(power);
    assert_eq!(look_into_crystal(&watched), "The power is gone.");
}

#[test]
#[ignore]
fn task_6_see_a_power_that_only_a_target_keeps() {
    let power = Rc::new(Power {
        effect: "hypnosis".to_string(),
    });
    let watched = Rc::downgrade(&power);
    let mut werner = human();
    werner.influenced_by = Some(power);
    assert_eq!(look_into_crystal(&watched), "I see hypnosis.");
    werner.influenced_by = None;
    assert_eq!(look_into_crystal(&watched), "The power is gone.");
}
