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
    todo!("give {human:?} the power of {effect}")
}

pub fn use_power(caster: &Human, target: &mut Human) {
    todo!("let {caster:?} influence {target:?}")
}

pub fn power_intensity(human: &Human) -> usize {
    todo!("count the owners of the power of {human:?}")
}

pub fn same_influence(first: &Human, second: &Human) -> bool {
    todo!("compare the influence on {first:?} and {second:?}")
}

pub fn watch_power(human: &Human) -> Option<Weak<Power>> {
    todo!("return a weak pointer to the power of {human:?}")
}

pub fn look_into_crystal(watched: &Weak<Power>) -> String {
    todo!("describe the power behind {watched:?}")
}
