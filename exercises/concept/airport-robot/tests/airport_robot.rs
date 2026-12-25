use airport_robot::*;

struct German;

impl Greeter for German {
    fn language_name(&self) -> String {
        "German".to_string()
    }

    fn greet(&self, name: &str) -> String {
        format!("Hallo {name}!")
    }
}

struct Klingon;

impl Greeter for Klingon {
    fn language_name(&self) -> String {
        "Klingon".to_string()
    }

    fn greet(&self, _: &str) -> String {
        "nuqneH".to_string()
    }

    fn farewell(&self, _: &str) -> String {
        "Qapla'".to_string()
    }
}

#[test]
fn task_1_say_hello_in_german() {
    assert_eq!(
        say_hello("Dietrich", &German),
        "I can speak German: Hallo Dietrich!"
    );
}

#[test]
#[ignore]
fn task_1_say_hello_in_klingon() {
    assert_eq!(say_hello("Worf", &Klingon), "I can speak Klingon: nuqneH");
}

#[test]
#[ignore]
fn task_2_italian_greeting() {
    assert_eq!(Italian.greet("Flora"), "Ciao Flora!");
}

#[test]
#[ignore]
fn task_2_say_hello_in_italian() {
    assert_eq!(
        say_hello("Flora", &Italian),
        "I can speak Italian: Ciao Flora!"
    );
}

#[test]
#[ignore]
fn task_3_welcome_from_lisbon() {
    assert_eq!(
        welcome_from_lisbon("Fabrício"),
        "I can speak Portuguese: Olá Fabrício!"
    );
}

#[test]
#[ignore]
fn task_3_welcome_someone_else_from_lisbon() {
    assert_eq!(
        welcome_from_lisbon("Manuela"),
        "I can speak Portuguese: Olá Manuela!"
    );
}

#[test]
#[ignore]
fn task_4_farewell_by_default() {
    assert_eq!(
        say_goodbye(&["Dietrich", "Jutta"], &German),
        ["Goodbye, Dietrich!", "Goodbye, Jutta!"]
    );
}

#[test]
#[ignore]
fn task_4_farewell_in_klingon() {
    assert_eq!(say_goodbye(&["Worf"], &Klingon), ["Qapla'"]);
}

#[test]
#[ignore]
fn task_4_farewell_in_italian() {
    assert_eq!(
        say_goodbye(&["Flora", "Bella"], &Italian),
        ["Arrivederci, Flora!", "Arrivederci, Bella!"]
    );
}

#[test]
#[ignore]
fn task_4_farewell_to_nobody() {
    assert_eq!(say_goodbye(&[], &German).len(), 0);
}

#[test]
#[ignore]
fn task_5_loud_italian() {
    assert_eq!(
        say_hello("Flora", &Loud { greeter: Italian }),
        "I can speak Italian: CIAO FLORA!"
    );
}

#[test]
#[ignore]
fn task_5_loud_german() {
    assert_eq!(
        say_hello("Jutta", &Loud { greeter: German }),
        "I can speak German: HALLO JUTTA!"
    );
}

#[test]
#[ignore]
fn task_5_loud_farewell_in_italian() {
    assert_eq!(
        say_goodbye(&["Flora"], &Loud { greeter: Italian }),
        ["ARRIVEDERCI, FLORA!"]
    );
}

#[test]
#[ignore]
fn task_5_loud_farewell_by_default() {
    assert_eq!(
        say_goodbye(&["Jutta"], &Loud { greeter: German }),
        ["GOODBYE, JUTTA!"]
    );
}

#[test]
#[ignore]
fn task_5_very_loud_german() {
    assert_eq!(
        Loud {
            greeter: Loud { greeter: German }
        }
        .greet("Uwe"),
        "HALLO UWE!"
    );
}
