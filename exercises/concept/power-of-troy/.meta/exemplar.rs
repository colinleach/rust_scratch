use std::rc::{Rc, Weak};

#[derive(Debug, PartialEq)]
pub struct Power {
    pub effect: String,
}

#[derive(Debug)]
pub struct Human {
    pub own_power: Option<Rc<Power>>,
    pub influenced_by: Option<Rc<Power>>,
}

pub fn manifest_power(human: &mut Human, effect: &str) {
    human.own_power = Some(Rc::new(Power {
        effect: effect.to_string(),
    }));
}

pub fn use_power(caster: &Human, target: &mut Human) {
    if let Some(power) = &caster.own_power {
        target.influenced_by = Some(Rc::clone(power));
    }
}

pub fn power_intensity(human: &Human) -> usize {
    match &human.own_power {
        Some(power) => Rc::strong_count(power),
        None => 0,
    }
}

pub fn same_influence(first: &Human, second: &Human) -> bool {
    match (&first.influenced_by, &second.influenced_by) {
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

pub fn watch_power(human: &Human) -> Option<Weak<Power>> {
    match &human.own_power {
        Some(power) => Some(Rc::downgrade(power)),
        None => None,
    }
}

pub fn look_into_crystal(watched: &Weak<Power>) -> String {
    match watched.upgrade() {
        Some(power) => format!("I see {}.", power.effect),
        None => "The power is gone.".to_string(),
    }
}
