# Concept tree for the Rust syllabus

Each box is a concept exercise, and each arrow is labelled with the concept that the exercise it points to teaches.
An arrow comes from a prerequisite concept's exercise.
Arrows implied by a longer path are left out: if C needs A and B, and B already needs A, only the arrow from B is drawn.

Pale green boxes have the concept's docs written, bright green boxes have the exercise too, and white boxes are still planned.

The diagram is generated from `LEARNING_PATH_ROADMAP.md`, which is the source of truth, by the `flowchart` Claude Code skill.
Don't edit it by hand.

Docs-only concepts have no exercise, so they don't appear, and arrows from them are left out: `shared-state`, `testing`, `macros`, `async`, `unsafe`.

```mermaid
graph TD

start(("Start")) -->|basics| basics["lasagna"]
style basics fill:#0f0

basics -->|booleans| booleans["annalyns-infiltration"]
style booleans fill:#0f0

booleans -->|numbers| numbers["currency-exchange"]
style numbers fill:#0f0

numbers -->|conditionals| conditionals["cars-assemble"]
style conditionals fill:#0f0

conditionals -->|bitwise-operations| bitwise-operations["secrets"]
style bitwise-operations fill:#0f0

conditionals -->|loops| loops["interest-is-interesting"]
style loops fill:#0f0

loops -->|ranges| ranges["chessboard"]
style ranges fill:#0f0

conditionals -->|strings| strings["log-levels"]
style strings fill:#0f0

strings -->|string-formatting| string-formatting["party-robot"]
style string-formatting fill:#0f0

strings -->|pattern-matching| pattern-matching["blackjack"]
style pattern-matching fill:#0f0

pattern-matching -->|tuples| tuples["tisbury-treasure-hunt"]
style tuples fill:#0f0

string-formatting -->|ownership| ownership["cloakroom"]
tuples -->|ownership| ownership["cloakroom"]
style ownership fill:#0f0

ownership -->|references| references["election-day"]
loops -->|references| references["election-day"]
style references fill:#0f0

references -->|vectors| vectors["elyses-enchantments"]
ranges -->|vectors| vectors["elyses-enchantments"]
style vectors fill:#0f0

vectors -->|slices| slices["bird-watcher"]
style slices fill:#0f0

slices -->|chars| chars["squeaky-clean"]
style chars fill:#0f0

references -->|structs| structs["bandwagoner"]
style structs fill:#0f0

structs -->|methods| methods["jedliks-toys"]
style methods fill:#0f0

structs -->|enums| enums["valentines-day"]
style enums fill:#0f0

enums -->|options| options["pizza-slices"]
style options fill:#0f0

options -->|boxes| boxes["pizza-pricing"]
methods -->|boxes| boxes["pizza-pricing"]
slices -->|boxes| boxes["pizza-pricing"]
style boxes fill:#0f0

options -->|results| results["password-checker"]
chars -->|results| results["password-checker"]
style results fill:#0f0

results -->|error-propagation| error-propagation["go"]
methods -->|error-propagation| error-propagation["go"]
style error-propagation fill:#0f0

options -->|hash-maps| hash-maps["gross-store"]
slices -->|hash-maps| hash-maps["gross-store"]
style hash-maps fill:#0f0

hash-maps -->|entry-api| entry-api["mecha-munch-management"]
style entry-api fill:#0f0

slices -->|closures| closures["coordinate-transformation"]
style closures fill:#0f0

closures -->|iterators| iterators["cheese-club"]
style iterators fill:#0f0

iterators -->|folds| folds["librarians-ledger"]
options -->|folds| folds["librarians-ledger"]
style folds fill:#0f0

hash-maps -->|hash-sets| hash-sets["gotta-snatch-em-all"]
iterators -->|hash-sets| hash-sets["gotta-snatch-em-all"]
style hash-sets fill:#0f0

options -->|generics| generics["treasure-chest"]
methods -->|generics| generics["treasure-chest"]
slices -->|generics| generics["treasure-chest"]
style generics fill:#0f0

generics -->|traits| traits["airport-robot"]
style traits fill:#0f0

traits -->|ordering| ordering["blorkemon-cards"]
iterators -->|ordering| ordering["blorkemon-cards"]
style ordering fill:#0f0

traits -->|operator-overloading| operator-overloading["hyperia-forex"]
style operator-overloading fill:#0f0

traits -->|conversions| conversions["magical-measurements"]
error-propagation -->|conversions| conversions["magical-measurements"]
style conversions fill:#0f0

traits -->|implementing-iterators| implementing-iterators["lucas-numbers"]
iterators -->|implementing-iterators| implementing-iterators["lucas-numbers"]
style implementing-iterators fill:#0f0

generics -->|lifetimes| lifetimes["poetry-club"]
iterators -->|lifetimes| lifetimes["poetry-club"]
style lifetimes fill:#0f0

traits -->|trait-objects| trait-objects["remote-control-competition"]
boxes -->|trait-objects| trait-objects["remote-control-competition"]
style trait-objects fill:#0f0

boxes -->|reference-counting| reference-counting["power-of-troy"]
style reference-counting fill:#0f0

reference-counting -->|interior-mutability| interior-mutability["visitors-book"]
results -->|interior-mutability| interior-mutability["visitors-book"]
style interior-mutability fill:#0f0

methods -->|modules| modules["red-vs-blue-darwin-style"]
options -->|modules| modules["red-vs-blue-darwin-style"]
style modules fill:#0f0

modules -->|crates| crates["captains-log"]
chars -->|crates| crates["captains-log"]
style crates fill:#0f0

iterators -->|threads| threads["quayside-crew"]
reference-counting -->|threads| threads["quayside-crew"]
results -->|threads| threads["quayside-crew"]
style threads fill:#0f0
```
