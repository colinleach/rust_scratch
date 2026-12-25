#[derive(Debug, Clone, PartialEq)]
pub enum Approval {
    Yes,
    // TODO: add the variants `No` and `Maybe`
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
    todo!("return the approval for the answer {answer}")
}

pub fn rate_activity(activity: &Activity) -> Approval {
    todo!("rate {activity:?}")
}

pub fn write_invitation(activity: &Activity) -> String {
    todo!("write an invitation to {activity:?}")
}

pub fn make_easier(activity: Activity) -> Activity {
    todo!("return an easier version of {activity:?}")
}
