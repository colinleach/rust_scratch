pub trait Greeter {
    fn language_name(&self) -> String;

    fn greet(&self, name: &str) -> String;

    fn farewell(&self, name: &str) -> String {
        format!("Goodbye, {name}!")
    }
}

pub struct Italian;

pub struct Portuguese;

pub struct Loud<G> {
    pub greeter: G,
}

pub fn say_hello(name: &str, greeter: &impl Greeter) -> String {
    let language = greeter.language_name();
    let greeting = greeter.greet(name);
    format!("I can speak {language}: {greeting}")
}

impl Greeter for Italian {
    fn language_name(&self) -> String {
        "Italian".to_string()
    }

    fn greet(&self, name: &str) -> String {
        format!("Ciao {name}!")
    }

    fn farewell(&self, name: &str) -> String {
        format!("Arrivederci, {name}!")
    }
}

impl Greeter for Portuguese {
    fn language_name(&self) -> String {
        "Portuguese".to_string()
    }

    fn greet(&self, name: &str) -> String {
        format!("Olá {name}!")
    }
}

pub fn welcome_from_lisbon(name: &str) -> String {
    say_hello(name, &Portuguese)
}

pub fn say_goodbye<G: Greeter>(names: &[&str], greeter: &G) -> Vec<String> {
    let mut lines = Vec::new();
    for name in names {
        lines.push(greeter.farewell(name));
    }
    lines
}

impl<G: Greeter> Greeter for Loud<G> {
    fn language_name(&self) -> String {
        self.greeter.language_name()
    }

    fn greet(&self, name: &str) -> String {
        self.greeter.greet(name).to_uppercase()
    }

    fn farewell(&self, name: &str) -> String {
        self.greeter.farewell(name).to_uppercase()
    }
}
