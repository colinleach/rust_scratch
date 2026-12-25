pub fn can_fast_attack(knight_is_awake: bool) -> bool {
    !knight_is_awake
}

pub fn can_spy(knight_is_awake: bool, archer_is_awake: bool, prisoner_is_awake: bool) -> bool {
    knight_is_awake || archer_is_awake || prisoner_is_awake
}

pub fn can_signal_prisoner(archer_is_awake: bool, prisoner_is_awake: bool) -> bool {
    prisoner_is_awake && !archer_is_awake
}

pub fn can_free_prisoner(
    knight_is_awake: bool,
    archer_is_awake: bool,
    prisoner_is_awake: bool,
    pet_dog_is_present: bool,
) -> bool {
    let can_free_with_dog = pet_dog_is_present && !archer_is_awake;
    let can_free_alone = prisoner_is_awake && !knight_is_awake && !archer_is_awake;
    can_free_with_dog || can_free_alone
}
