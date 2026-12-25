pub fn get_card(stack: &[u32], position: usize) -> u32 {
    stack[position]
}

pub fn exchange_card(stack: &mut [u32], position: usize, replacement: u32) {
    stack[position] = replacement;
}

pub fn insert_card_at_top(stack: &mut Vec<u32>, card: u32) {
    stack.push(card);
}

pub fn remove_card(stack: &mut Vec<u32>, position: usize) -> u32 {
    stack.remove(position)
}

pub fn remove_card_from_top(stack: &mut Vec<u32>) {
    stack.pop();
}

pub fn insert_card_at_bottom(stack: &mut Vec<u32>, card: u32) {
    stack.insert(0, card);
}

pub fn has_size(stack: &[u32], size: usize) -> bool {
    stack.len() == size
}

pub fn new_stack(highest: u32) -> Vec<u32> {
    let mut stack = Vec::new();
    for card in 1..=highest {
        stack.push(card);
    }
    stack
}

pub fn move_top_to_bottom(stack: &mut Vec<u32>) {
    if !stack.is_empty() {
        let top = stack.len() - 1;
        let card = remove_card(stack, top);
        insert_card_at_bottom(stack, card);
    }
}
