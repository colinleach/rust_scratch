#[derive(Debug, Clone, PartialEq)]
pub struct Coach {
    pub name: String,
    pub former_player: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub wins: u32,
    pub losses: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Team {
    pub name: String,
    pub coach: Coach,
    pub stats: Stats,
}

pub fn create_stats(wins: u32, losses: u32) -> Stats {
    Stats { wins, losses }
}

pub fn games_played(stats: &Stats) -> u32 {
    stats.wins + stats.losses
}

pub fn create_team(name: &str, coach: Coach, stats: Stats) -> Team {
    Team {
        name: name.to_string(),
        coach,
        stats,
    }
}

pub fn replace_coach(team: Team, new_coach: Coach) -> Team {
    Team {
        coach: new_coach,
        ..team
    }
}

pub fn is_same_team(first: &Team, second: &Team) -> bool {
    first == second
}

pub fn record_win(team: &mut Team) {
    team.stats.wins += 1;
}

pub fn root_for_team(team: &Team) -> bool {
    team.coach.name == "Gregg Popovich"
        || team.coach.former_player
        || team.name == "Chicago Bulls"
        || team.stats.wins >= 60
        || team.stats.losses > team.stats.wins
}
