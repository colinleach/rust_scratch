# Instructions

You are doing some more work on remote-controlled cars.

An experimental car has been developed, and the test track has to deal with both production and experimental cars.
More kinds of cars may follow, so the track works with a trait, `RemoteControlCar`, which is defined for you.

## 1. Build the two kinds of cars

Complete the three methods of the trait for both types of cars:

- `drive` adds 10 to the distance of a `ProductionCar`, and 20 to that of an `ExperimentalCar`;
- `distance` returns the distance that the car has travelled so far;
- `name` returns `production car` or `experimental car <NUMBER>`.

```rust
let mut car = ExperimentalCar { number: 3, distance: 100 };
car.drive();
car.distance(); // => 120
car.name(); // => "experimental car 3"
```

## 2. Take a car for a test drive

Complete the function `test_drive`.
It takes a mutable reference to a car of any kind, lets the car drive once, and returns how far it went this time.

```rust
let mut car = ProductionCar { distance: 50 };
test_drive(&mut car); // => 10
car.distance; // => 60
```

## 3. Build a car to order

Complete the function `build_car`.
It takes an order, and returns a new car in a box:

- for `"production"`, a production car;
- for `"experimental"`, an experimental car with the number 1;
- for anything else, `None`.

A new car has not travelled yet.

```rust
let car = build_car("experimental").unwrap();
car.name(); // => "experimental car 1"
```

## 4. Race

Complete the function `race`.
It takes a list of cars and a number of rounds, and lets each car drive once in each round.

```rust
let mut cars: Vec<Box<dyn RemoteControlCar>> = vec![
    Box::new(ProductionCar { distance: 0 }),
    Box::new(ExperimentalCar { number: 7, distance: 0 }),
];
race(&mut cars, 3);
cars[0].distance(); // => 30
cars[1].distance(); // => 60
```

## 5. Find the leader

Complete the function `leader`.
It takes a list of cars, and returns the name of the car that has travelled farthest.
If several have travelled equally far, it returns the first of them in the list.
Without any cars, it returns `None`.

```rust
let cars: Vec<Box<dyn RemoteControlCar>> = vec![
    Box::new(ProductionCar { distance: 30 }),
    Box::new(ExperimentalCar { number: 7, distance: 60 }),
];
leader(&cars); // => Some("experimental car 7")
```
