pub fn welcome(name: &str) -> String {
    format!("Welcome to my party, {name}!")
}

pub fn happy_birthday(name: &str, age: u32) -> String {
    format!("Happy birthday {name}! You are now {age} years old!")
}

pub fn guest_line(name: &str, table: u32) -> String {
    format!("{name:<12}|{table:>4}")
}

pub fn assign_table(
    name: &str,
    table: u32,
    neighbor: &str,
    direction: &str,
    distance: f64,
) -> String {
    let greeting = welcome(name);
    let table_line = format!(
        "You have been assigned to table {table:03}. Your table is {direction}, exactly {distance:.1} meters from here."
    );
    format!("{greeting}\n{table_line}\nYou will be sitting next to {neighbor}.")
}
