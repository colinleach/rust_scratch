#[derive(Debug, Clone, PartialEq)]
pub struct Coach {
    pub name: String,
    pub former_player: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    // TODO: add the fields `wins` and `losses`
}

#[derive(Debug, Clone, PartialEq)]
pub struct Team {
    pub name: String,
    pub coach: Coach,
    pub stats: Stats,
}

pub fn create_stats(wins: u32, losses: u32) -> Stats {
    todo!("return stats with {wins} wins and {losses} losses")
}

pub fn games_played(stats: &Stats) -> u32 {
    todo!("return the number of games in {stats:?}")
}

pub fn create_team(name: &str, coach: Coach, stats: Stats) -> Team {
    todo!("return the team {name} with {coach:?} and {stats:?}")
}

pub fn replace_coach(team: Team, new_coach: Coach) -> Team {
    todo!("return {team:?} with the new coach {new_coach:?}")
}

pub fn is_same_team(first: &Team, second: &Team) -> bool {
    todo!("are {first:?} and {second:?} the same?")
}

pub fn record_win(team: &mut Team) {
    todo!("add a win to {team:?}")
}

pub fn root_for_team(team: &Team) -> bool {
    todo!("should you root for {team:?}?")
}
