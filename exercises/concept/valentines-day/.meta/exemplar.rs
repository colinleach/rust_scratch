#[derive(Debug, Clone, PartialEq)]
pub enum Approval {
    Yes,
    No,
    Maybe,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cuisine {
    Korean,
    Turkish,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Genre {
    Crime,
    Horror,
    Romance,
    Thriller,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Activity {
    BoardGame,
    Chill,
    Movie(Genre),
    Restaurant(Cuisine),
    Walk(u32),
}

pub fn read_answer(answer: &str) -> Approval {
    match answer {
        "yes" => Approval::Yes,
        "no" => Approval::No,
        _ => Approval::Maybe,
    }
}

pub fn rate_activity(activity: &Activity) -> Approval {
    match activity {
        Activity::BoardGame | Activity::Chill => Approval::No,
        Activity::Movie(Genre::Romance) => Approval::Yes,
        Activity::Movie(_) => Approval::No,
        Activity::Restaurant(Cuisine::Korean) => Approval::Yes,
        Activity::Restaurant(Cuisine::Turkish) => Approval::Maybe,
        Activity::Walk(0..3) => Approval::Yes,
        Activity::Walk(3..5) => Approval::Maybe,
        Activity::Walk(_) => Approval::No,
    }
}

pub fn write_invitation(activity: &Activity) -> String {
    match activity {
        Activity::BoardGame => "Shall we play a board game?".to_string(),
        Activity::Chill => "Shall we chill out?".to_string(),
        Activity::Movie(genre) => format!("Shall we watch a movie ({genre:?})?"),
        Activity::Restaurant(cuisine) => format!("Shall we go to a {cuisine:?} restaurant?"),
        Activity::Walk(kilometers) => format!("Shall we walk {kilometers} km?"),
    }
}

pub fn make_easier(activity: Activity) -> Activity {
    match activity {
        Activity::Walk(kilometers) => Activity::Walk(kilometers / 2),
        Activity::Movie(Genre::Horror) => Activity::Movie(Genre::Crime),
        other => other,
    }
}
