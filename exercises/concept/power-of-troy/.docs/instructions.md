# Instructions

This exercise takes you to the world of Troy.
Many of its people possess *powers*, with which they influence others.

You are going to model these powers.
The structs `Power` and `Human` are defined for you.
A human may have a power of their own, and may be influenced by a power, which can belong to somebody else.
So one `Power` can be shared by many humans.

## 1. Give power to the people

Complete the function `manifest_power`.
It takes a mutable reference to a human and the effect of a power.
It makes a new power, and gives it to the human as their own.
If they had a power before, the new one replaces it.

```rust
let mut eleven = Human { own_power: None, influenced_by: None };
manifest_power(&mut eleven, "psychokinesis");
eleven.own_power.unwrap().effect == "psychokinesis"; // => true
```

## 2. Use the power

Complete the function `use_power`.
It takes a reference to the caster, and a mutable reference to the target.
Afterwards, the target is influenced by the power of the caster.
It has to be the same power, and not a copy of it.

The influence stays, even when the caster is gone.
If the caster has no power, nothing happens.

```rust
let mut pamela = Human { own_power: None, influenced_by: None };
let mut werner = Human { own_power: None, influenced_by: None };
manifest_power(&mut pamela, "control pheromones");
use_power(&pamela, &mut werner);
werner.influenced_by.unwrap().effect == "control pheromones"; // => true
```

## 3. Measure the intensity of a power

The more humans a power touches, the more intense it is.

Complete the function `power_intensity`.
It takes a reference to a human, and returns how many pointers there are to their own power.
This includes the one of the human.
Without a power, the intensity is 0.

```rust
let mut pamela = Human { own_power: None, influenced_by: None };
let mut werner = Human { own_power: None, influenced_by: None };
manifest_power(&mut pamela, "control pheromones");
power_intensity(&pamela); // => 1
use_power(&pamela, &mut werner);
power_intensity(&pamela); // => 2
```

## 4. Compare the influence

Two humans behave strangely.
Is somebody controlling both of them?

Complete the function `same_influence`.
It takes references to two humans, and returns `true` if both are influenced by the very same power.
Two different powers with the same effect do not count, and neither do two humans without any influence.

```rust
let mut pamela = Human { own_power: None, influenced_by: None };
let mut werner = Human { own_power: None, influenced_by: None };
let mut selina = Human { own_power: None, influenced_by: None };
manifest_power(&mut pamela, "hypnosis");
use_power(&pamela, &mut werner);
same_influence(&werner, &selina); // => false
use_power(&pamela, &mut selina);
same_influence(&werner, &selina); // => true
```

## 5. Watch a power

The sages of Troy watch powers through a crystal.
They must not change the intensity of a power, or keep it alive.

Complete the function `watch_power`.
It takes a reference to a human, and returns a `Weak` pointer to their own power, or `None` if they have no power.

```rust
let mut eleven = Human { own_power: None, influenced_by: None };
manifest_power(&mut eleven, "psychokinesis");
let watched = watch_power(&eleven);
watched.is_some(); // => true
power_intensity(&eleven); // => 1
```

## 6. Look into the crystal

Complete the function `look_into_crystal`.
It takes a reference to a `Weak` pointer to a power.
If the power still exists, it returns `I see <EFFECT>.`, and otherwise `The power is gone.`

```rust
let mut eleven = Human { own_power: None, influenced_by: None };
manifest_power(&mut eleven, "psychokinesis");
let watched = watch_power(&eleven).unwrap();
look_into_crystal(&watched); // => "I see psychokinesis."
eleven.own_power = None;
look_into_crystal(&watched); // => "The power is gone."
```
