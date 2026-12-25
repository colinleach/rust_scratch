# Instructions

You are a big sports fan, and you have just discovered a passion for basketball.
You are digging into the history of the NBA, and keep track of teams, coaches, and their wins and losses.

As you do not have a favorite team yet, you will also develop a way to decide which team to root for.

The structs `Coach` and `Team` are defined for you, and `Stats` is only begun.

## 1. Create the stats of a team

First, complete the struct `Stats`.
It needs two public fields of type `u32`:

- `wins`: the number of games that the team has won;
- `losses`: the number of games that the team has lost.

Leave the line with `#[derive(...)]` in place, since the tests need it.

Then complete the function `create_stats`.
It takes the number of wins and of losses, and returns the stats.

```rust
create_stats(58, 24); // => Stats { wins: 58, losses: 24 }
```

## 2. Count the games

Complete the function `games_played`.
It takes a reference to the stats, and returns the number of games, won and lost.

```rust
let stats = create_stats(58, 24);
games_played(&stats); // => 82
```

## 3. Create a team

Complete the function `create_team`.
It takes the name of the team, its coach and its stats, and returns the team.

```rust
let coach = Coach {
    name: "Larry Bird".to_string(),
    former_player: true,
};
let pacers = create_team("Indiana Pacers", coach, create_stats(58, 24));
pacers.name; // => "Indiana Pacers"
pacers.coach.former_player; // => true
```

## 4. Replace the coach

The owners of a team are impatient, and bad results often lead to a new coach.

Complete the function `replace_coach`.
It takes a team and a new coach, and returns the team with the new coach.
All the rest stays the same.

```rust
let coach = Coach {
    name: "Larry Bird".to_string(),
    former_player: true,
};
let new_coach = Coach {
    name: "Isiah Thomas".to_string(),
    former_player: true,
};
let pacers = create_team("Indiana Pacers", coach, create_stats(58, 24));
let pacers = replace_coach(pacers, new_coach);
pacers.coach.name; // => "Isiah Thomas"
```

## 5. Check for the same team

Sometimes a team ends up in your notes twice.

Complete the function `is_same_team`.
It takes references to two teams, and returns `true` if everything about them is the same, and `false` otherwise.

```rust
let coach = Coach {
    name: "Larry Bird".to_string(),
    former_player: true,
};
let pacers = create_team("Indiana Pacers", coach.clone(), create_stats(58, 24));
let lakers = create_team("LA Lakers", coach, create_stats(61, 21));
is_same_team(&pacers, &lakers); // => false
```

## 6. Record a win

Complete the function `record_win`.
It takes a mutable reference to a team, and adds one to its wins.
It returns nothing.

```rust
let coach = Coach {
    name: "Larry Bird".to_string(),
    former_player: true,
};
let mut pacers = create_team("Indiana Pacers", coach, create_stats(58, 24));
record_win(&mut pacers);
pacers.stats; // => Stats { wins: 59, losses: 24 }
```

## 7. Check if you should root for a team

You root for a team if at least one of these is true:

- the name of the coach is `"Gregg Popovich"`;
- the coach is a former player;
- the name of the team is `"Chicago Bulls"`;
- the team has won 60 or more games;
- the team has more losses than wins.

Complete the function `root_for_team`.
It takes a reference to a team, and returns `true` if you should root for it, and `false` if not.

```rust
let coach = Coach {
    name: "Gregg Popovich".to_string(),
    former_player: false,
};
let spurs = create_team("San Antonio Spurs", coach, create_stats(56, 26));
root_for_team(&spurs); // => true
```
