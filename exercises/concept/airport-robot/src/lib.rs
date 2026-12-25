pub trait Greeter {
    fn language_name(&self) -> String;

    fn greet(&self, name: &str) -> String;

    fn farewell(&self, name: &str) -> String {
        todo!("say goodbye to {name}")
    }
}

pub struct Italian;

pub struct Portuguese;

pub struct Loud<G> {
    pub greeter: G,
}

pub fn say_hello(name: &str, greeter: &impl Greeter) -> String {
    todo!("greet {name} in {}", greeter.language_name())
}

impl Greeter for Italian {
    fn language_name(&self) -> String {
        todo!("return the name of the language")
    }

    fn greet(&self, name: &str) -> String {
        todo!("greet {name} in Italian")
    }
}

// TODO: implement the trait `Greeter` for `Portuguese`

pub fn welcome_from_lisbon(name: &str) -> String {
    todo!("let the robot greet {name} in Portuguese")
}

pub fn say_goodbye<G: Greeter>(names: &[&str], greeter: &G) -> Vec<String> {
    todo!("say goodbye to {names:?} in {}", greeter.language_name())
}

impl<G: Greeter> Greeter for Loud<G> {
    fn language_name(&self) -> String {
        todo!("return the language of the greeter inside")
    }

    fn greet(&self, name: &str) -> String {
        todo!("greet {name} loudly")
    }
}
