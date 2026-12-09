use std::fmt::Debug;

pub fn find_min<T: Ord>(arr: &[T]) -> Option<usize> {
    let mut min = 0;
    for i in 1..arr.len() {
        if arr[min] < arr[i] {
            min = i;
        }
    }
    Some(min)
}

pub fn find_max<T: Ord>(arr: &[T]) -> usize {
    let mut max: usize = 0;
    for i in 1..arr.len() {
        if arr[i] > arr[max] {
            max = i;
        }
    }
    max
}

/// find max size using 2 pointer running from both sides.
/// checking the pointers with current maximum.
pub fn find_max_2_pointers<T: Ord + Debug>(arr: &[T]) -> usize {
    let mut rl: (usize, usize) = (0, arr.len() - 1);
    let mut max_duo: (usize, usize) = (0, arr.len() - 1);
    while rl.0 < rl.1 {
        if arr[max_duo.0] < arr[rl.0 + 1] {
            max_duo.0 = rl.0 + 1;
        }
        if arr[max_duo.1] < arr[rl.1 - 1] {
            max_duo.1 = rl.1 - 1;
        }
        rl.0 += 1;
        rl.1 -= 1;
    }
    if max_duo.0 > max_duo.1 { max_duo.0 } else { max_duo.1 }
}

/// special one:
/// - used array.chunks(2) -> gives  [0,1] => to compair.
/// - compaired [0,1] -> smaller and bigger,
///   - the smaller is then compaired with smallest and bigger with bigest
/// - but comparision is useless if we cant get the "INDEX"
/// - to get the indes we used pair_loop to count the loop no.
///   - if loop is 3rd => pair_loop * 2 = 6 th index=> so we areach to the index needed.
///   - depending on.
///   > se => StartEnd
///   > ret => Return
pub fn paired_comparision_find_min_max<T: Ord + Debug + Copy>(arr: &[T]) -> Option<(usize, usize)> {
    let mut sb: (T, T) = (arr[0], arr[arr.len() - 1]);
    let mut ret: (usize, usize) = (0, arr.len() - 1);
    let mut pair_loop = 0;
    for pair in arr.chunks(2) {
        if pair[0] > pair[1] {
            if pair[0] > sb.1 {
                sb.1 = pair[0];
                ret.1 = pair_loop * 2;
            }
            if pair[1] < sb.0 {
                sb.0 = pair[1];
                ret.0 = (pair_loop * 2) + 1;
            }
        } else {
            if pair[1] > sb.1 {
                sb.1 = pair[1];
                ret.1 = (pair_loop * 2) + 1;
            }
            if pair[0] < sb.0 {
                sb.0 = pair[0];
                ret.0 = pair_loop * 2;
            }
        }
        pair_loop += 1;
    }
    Some(ret)
}

/// same abouve funciton but this time we took:
/// s and b seperate small n big with (T, usize);
/// compaired start and end sta_end and set s and big,
/// and then started 2 pointers and comparision directly.
pub fn paired_find_min_max_raw<T: Ord + Copy>(arr: &[T]) -> Option<(usize, usize)> {
    if arr.is_empty() {
        return None;
    } else if arr.len() < 2 {
        return Some((0, 0));
    }
    let mut s: (T, usize);
    let mut b: (T, usize);
    let mut str_end: (usize, usize) = (0, arr.len() - 1);
    if arr[str_end.0] < arr[str_end.1] {
        s = (arr[str_end.0], str_end.0);
        b = (arr[str_end.1], str_end.1);
    } else {
        s = (arr[str_end.1], str_end.1);
        b = (arr[str_end.0], str_end.0);
    }
    // since we checked once lets incriment them.
    str_end.0 += 1;
    str_end.1 -= 1;

    while str_end.0 < str_end.1 {
        if arr[str_end.0] > arr[str_end.1] {
            if arr[str_end.0] > b.0 {
                b.0 = arr[str_end.0];
                b.1 = str_end.0;
            }
            if arr[str_end.1] < s.0 {
                s.0 = arr[str_end.1];
                s.1 = str_end.1;
            }
        } else {
            if arr[str_end.1] > b.0 {
                b.0 = arr[str_end.1];
                b.1 = str_end.1;
            }
            if arr[str_end.0] < s.0 {
                s.0 = arr[str_end.0];
                s.1 = str_end.0;
            }
        }

        str_end.0 += 1;
        str_end.1 -= 1;
    }
    Some((s.1, b.1))
}
