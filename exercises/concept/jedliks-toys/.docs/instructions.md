# Instructions

In this exercise you will be playing with remote controlled cars, and find out which of them can win a race.

Each car has its own speed and battery drain:

- the *speed* is the number of meters that the car covers each time you drive it;
- the *battery drain* is the percentage of the battery that this uses up, which is at least 1.

A new car has a full battery (100%), and has not driven yet.

The struct `Car` has no fields yet.
The tests only call its methods, so the fields are up to you.

## 1. Build a car

Decide what a car has to remember, and add the fields to the struct `Car`.

Then complete three functions:

- `new` takes the speed and the battery drain, and returns a new car.
- `display_distance` returns the distance that the car has driven so far, as shown on its LED display.
- `display_battery` returns the charge that is left, as shown on the same display.

```rust
let car = Car::new(5, 2);
car.display_distance(); // => "Driven 0 meters"
car.display_battery(); // => "Battery at 100%"
```

## 2. Drive the car

Complete the method `drive`.
It adds the car's speed to the distance, and takes the battery drain off the battery.
If the charge that is left is less than the battery drain, the car does not move, and nothing changes.

```rust
let mut car = Car::new(5, 2);
car.drive();
car.display_distance(); // => "Driven 5 meters"
car.display_battery(); // => "Battery at 98%"
```

## 3. Check if a car can finish a race

Complete the method `can_finish`.
It takes the length of a race track in meters.
It returns `true` if the car can drive at least this distance with the charge that it has now, and `false` if not.
The car itself does not change.

```rust
let car = Car::new(5, 2);
car.can_finish(100); // => true
car.can_finish(300); // => false
```

## 4. Create a nitro car

The best-selling car is the nitro version, with a speed of 50 and a battery drain of 4.

Complete the associated function `nitro`, which returns a new car of this kind.

```rust
let mut car = Car::nitro();
car.drive();
car.display_distance(); // => "Driven 50 meters"
car.display_battery(); // => "Battery at 96%"
```

## 5. Change the battery

You can bring a car to the workshop, where it gets a new battery.

Complete the method `change_battery`.
It takes the car itself, and returns it with a full battery.
All the rest stays the same, including the distance.

```rust
let mut car = Car::new(5, 2);
car.drive();
let car = car.change_battery();
car.display_distance(); // => "Driven 5 meters"
car.display_battery(); // => "Battery at 100%"
```
