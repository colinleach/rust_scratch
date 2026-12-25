pub fn total_bird_count(birds_per_day: &[u32]) -> u32 {
    let mut total = 0;
    for birds in birds_per_day {
        total += birds;
    }
    total
}

pub fn birds_in_week(birds_per_day: &[u32], week: usize) -> u32 {
    let start = (week - 1) * 7;
    total_bird_count(&birds_per_day[start..start + 7])
}

pub fn has_day_without_birds(birds_per_day: &[u32]) -> bool {
    birds_per_day.contains(&0)
}

pub fn busy_days(birds_per_day: &[u32], minimum: u32) -> u32 {
    let mut days = 0;
    for birds in birds_per_day {
        if *birds >= minimum {
            days += 1;
        }
    }
    days
}

pub fn last_week(birds_per_day: &[u32]) -> &[u32] {
    if birds_per_day.len() < 7 {
        birds_per_day
    } else {
        &birds_per_day[birds_per_day.len() - 7..]
    }
}

pub fn fix_bird_count_log(birds_per_day: &mut [u32]) {
    for day in (0..birds_per_day.len()).step_by(2) {
        birds_per_day[day] += 1;
    }
}
