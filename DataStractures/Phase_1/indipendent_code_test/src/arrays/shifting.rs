///|peration                    | What happens  |
///| --                         | --            |
///|Left rotation               |First element moves to the end|
///|Right rotation              |Last element moves to the beginning|
///|Right shift                 |Elements move right, with the last element discarded or returned|
///|Right shift for insertion   |Elements move right, leaving a position available|
///
///> above is the info for types.
pub fn shift_elements_right_my<T: Copy>(arr: &mut [T]) {
    for i in (0..arr.len() - 1).rev() {
        let current = arr[i];
        arr[i] = arr[i - 1];
        arr[i - 1] = current
    }
}

pub fn shift_elements_right_to_make_space<T: Copy>(arr: &mut [T]) {
    let mut len = arr.len() - 1;
    let tail = arr[len];

    while len > 0 {
        arr[len] = arr[len - 1];
        len -= 1
    }
    arr[0] = tail;
}

pub fn left_rotation_first_move_to_last<T: Copy>(arr: &mut [T]) {
    if arr.is_empty() {
        return;
    }
    let first = arr[0];
    for i in 0..(arr.len() - 1) {
        arr[i] = arr[i + 1];
    }
    arr[arr.len() - 1] = first;
}

pub fn right_rotation_last_move_to_first<T: Copy>(arr: &mut [T]) {
    if arr.is_empty() {
        return;
    }
    let last = arr[arr.len() - 1];

    let mut len = arr.len() - 1;
    while len > 0 {
        println!("len: {len}");
        arr[len] = arr[len - 1];
        len -= 1;
    }
    arr[0] = last;
}
