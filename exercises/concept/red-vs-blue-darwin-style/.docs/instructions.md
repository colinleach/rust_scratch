# Instructions

The management has started to apply Darwinian principles to a project with remote-controlled cars.
The developers are split into two teams, _Red_ and _Blue_, and each improves the design in its own way.

The two teams do not talk to each other, and so they use the same names for their types.
To keep them apart, each team has a module of its own.
Your job is to complete the code, and to combine the work of the teams for a race.

## 1. Build the motor of the red team

Complete two functions in the module `red`:

- `Motor::new` takes the power of the motor;
- `power` returns it.

The rules of the race allow a power of 100 at most.
If somebody asks for more, the motor gets a power of 100.
The field is private, so nobody can cheat.

```rust
red::Motor::new(80).power(); // => 80
red::Motor::new(5000).power(); // => 100
```

## 2. Build the motor of the blue team

The blue team has a different idea, and builds its motors from cells.

Complete two functions in the module `blue`:

- `Motor::new` takes the number of cells;
- `power` returns the power of the motor, which is 15 for each cell.

How strong a cell is remains a secret of the team, so do not make this number public.

```rust
blue::Motor::new(4).power(); // => 60
```

## 3. Report on the motors

Inside of each team's module there is another module, `telemetry`.

Complete the function `report` in both of them.
It takes a reference to a motor of its own team, and returns a text:

- `red motor: <POWER>` for the red team;
- `blue motor: <POWER> from <CELLS> cells` for the blue team.

```rust
red::telemetry::report(&red::Motor::new(80)); // => "red motor: 80"
blue::telemetry::report(&blue::Motor::new(4)); // => "blue motor: 60 from 4 cells"
```

Leave the fields of the motors private.

## 4. Find the winner

Complete the function `winner`, which is outside of the two modules.
It takes references to a red and a blue motor, and returns the team with the stronger one.
If both are equally strong, it returns `None`.

```rust
winner(&red::Motor::new(80), &blue::Motor::new(4)); // => Some(Red)
winner(&red::Motor::new(60), &blue::Motor::new(4)); // => None
```

## 5. Hire a referee

Somebody neutral should announce the result.

First, write a module `referee` with a public function `announce`.
It takes the winner as an `Option<Team>`, and returns `Red wins!`, `Blue wins!` or `It is a draw.`

Then complete the function `announce_race`.
It takes references to the two motors, and lets the referee announce the winner.

```rust
announce_race(&red::Motor::new(80), &blue::Motor::new(6)); // => "Blue wins!"
```
