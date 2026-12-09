use std::fmt::Debug;
pub fn arr_reversel_two_pointers<T>(arr: &mut [T]) {
    if arr.is_empty() || arr.len() < 2 {
        println!("array is either empty or has only 1 element.");
        return;
    }
    // let mut rl: (usize, usize) = (0, arr.len() - 1);
    // while rl.0 < rl.1 {
    //     arr.swap(rl.0, rl.1);
    //     rl.0 += 1;
    //     rl.1 -= 1;
    // }

    // Y: OR

    let (mut right, mut left) = (0, arr.len() - 1);
    while left < right {
        arr.swap(left, right);
        left += 1;
        right -= 1;
    }
}

pub fn arr_reversal_two_p<T: Ord + Copy>(arr: &mut [T]) {
    if arr.is_empty() || arr.len() < 2 {
        println!("Array is either empty or has only 1 element.");
        return;
    }
    let mut lr: (usize, usize) = (0, arr.len() - 1);
    let mut lv_fv: (T, T);

    while lr.0 < lr.1 {
        lv_fv = (arr[lr.0], arr[lr.1]);
        arr[lr.0] = lv_fv.1;
        arr[lr.1] = lv_fv.0;
        lr.0 += 1;
        lr.1 -= 1;
    }
}
