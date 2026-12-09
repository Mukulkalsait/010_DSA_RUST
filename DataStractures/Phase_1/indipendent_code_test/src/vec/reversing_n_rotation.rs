use std::fmt::Debug;

/// G: Isntead of Vec<T> => can use [T]
///  - more generic -> Arr, String, Vec.
pub fn rev_2_pointers<T: Copy>(vec: &mut Vec<T>) {
    if vec.is_empty() || vec.len() < 2 {
        return;
    }
    let mut se: (usize, usize) = (0, vec.len() - 1);
    while se.0 < se.1 {
        // let x = vec[se.0];
        // vec[se.0] = vec[se.1];
        // vec[se.1] = x;

        // Y: OR
        vec.swap(se.0, se.1);
        se.0 += 1;
        se.1 -= 1;
    }
}

/// This will work.
pub fn rev_vec_using_extra_space<T>(vec_x: Vec<T>) -> Vec<T> {
    if vec_x.is_empty() || vec_x.len() < 2 {
        return vec_x;
    }
    let mut vec_new: Vec<T> = Vec::with_capacity(vec_x.len());
    for item in vec_x.into_iter().rev() {
        vec_new.push(item);
    }
    vec_new
}

/// we are just giving reverse array to someting else not reversing the array.
pub fn reverse_fasters<T>(arr: Vec<T>) -> Vec<T> {
    if arr.is_empty() || arr.len() < 2 {
        return arr;
    }
    arr.into_iter().rev().collect()
}

/// left rotation: SHIFT EVERY ELEMENT LEFT.
pub fn left_rotation_one_pos<T: Copy>(vec: &mut [T]) {
    if vec.is_empty() || vec.len() < 2 {
        return;
    }
    let start = vec[0];
    let last = vec.len() - 1;
    for i in 1..=last {
        vec[i - 1] = vec[i];
    }
    vec[last] = start;
}

pub fn right_rotation_one<T: Copy>(vec: &mut [T]) {
    if vec.is_empty() || vec.len() < 2 {
        return;
    }
    let last = vec[vec.len() - 1];
    for i in (1..vec.len()).rev() {
        vec[i] = vec[i - 1];
    }
    vec[0] = last;
}

pub fn left_rotation_by_k_num_griddy1<T: Copy>(vec: &mut [T], k: usize) {
    if vec.is_empty() || vec.len() < 2 {
        return;
    }
    fn rotate<T: Copy>(vec: &mut [T]) {
        let start = vec[0];
        let last = vec.len() - 1;
        for i in 1..=last {
            vec[i - 1] = vec[i];
        }
        vec[last] = start;
    }
    for _i in 0..k {
        rotate(vec);
    }
}

/// |--- 1 ---|---------- mid ----------|--- 1x ---|
/// | transfer|>󱞤
///   x <-------y and so on             |             |
///                               y<------z + <-------|
pub fn right_rotation_by_k_greedy_2<T: Copy + Debug>(vec: &mut [T], k: usize) {
    if vec.is_empty() || vec.len() < 2 {
        return;
    }
    let mut new_v: Vec<T> = Vec::with_capacity(k);
    let movement_num = k - 1; // 3 - 1 => 2
    let last_mov = vec.len() - k; // 10 - 3 => 7
    let mut x = 0;
    for i in 0..vec.len() {
        // 0->9|10
        if movement_num >= i {
            new_v.push(vec[i]);
        } else if i < last_mov {
            vec[i - (movement_num + 1)] = vec[i];
        } else {
            vec[i - (movement_num + 1)] = vec[i];
            vec[i] = new_v[x];
            x += 1;
        }
    }
}

pub fn rotation_by_3_reversal_with_direction<T: Copy>(vec: &mut [T], k: usize, is_right: bool) {
    if vec.is_empty() || vec.len() < 2 {
        return;
    }
    let len = vec.len();
    if !is_right {
        vec[0..k].reverse(); // 0 ->| 3
        vec[k..len].reverse(); // 3 -> | 10
        vec.reverse();
    } else {
        let kr = vec.len() - k; // kr = 7
        vec[0..kr].reverse(); // 0 =>| 7
        vec[kr..len].reverse(); // 7 -> | 10
        vec.reverse();
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use test_case::test_case;

    use super::*;

    #[test_case(vec![4, 9, 5, 0, 3, 4, 12], vec![12, 4, 3, 0, 5, 9, 4])]
    #[test_case(vec![0], vec![0])]
    fn rev_2_pointers_test<T: Copy + Eq + PartialEq + Debug>(rev: Vec<T>, vec_x: Vec<T>) {
        let mut vec1 = vec_x;
        rev_2_pointers(&mut vec1);
        assert_eq!(vec1, rev);
    }

    #[test_case(vec![4, 9, 5, 0, 3, 4, 12], vec![12, 4, 3, 0, 5, 9, 4])]
    #[test_case(vec![0], vec![0])]
    fn rev_extra_space<T: Copy + Eq + PartialEq + Debug>(vec_x: Vec<T>, rev: Vec<T>) {
        let x = rev_vec_using_extra_space(vec_x);
        assert_eq!(x, rev);
    }

    #[test_case(vec![4, 9, 5, 0, 3, 4, 12], vec![12, 4, 3, 0, 5, 9, 4])]
    #[test_case(vec![0], vec![0])]
    fn reverse_faster_test<T: Copy + PartialEq + Debug>(vec: Vec<T>, rev: Vec<T>) {
        let vecx = reverse_fasters(vec);
        assert_eq!(vecx, rev);
    }

    #[test_case(vec![4,7,1,5,39,12],vec![7,1,5,39,12,4])]
    #[test_case(vec![0], vec![0])]
    fn left_rotate_1_tess<T: Copy + PartialEq + Debug>(vec: Vec<T>, res: Vec<T>) {
        let mut vx = vec.clone();
        left_rotation_one_pos(&mut vx);
        assert_eq!(vx, res);
    }

    #[test_case(vec![7,1,5,39,12,4],vec![4,7,1,5,39,12])]
    #[test_case(vec![0], vec![0])]
    fn test_right_rotation_test<T: Copy + PartialEq + Debug>(vec: Vec<T>, res: Vec<T>) {
        let mut vx = vec.clone();
        right_rotation_one(&mut vx);
        assert_eq!(vx, res);
    }

    #[test_case(vec![0], vec![0],19)]
    #[test_case(vec![4,7,1,5,39,12],vec![5,39,12,4,7,1], 3)]
    fn left_rotation_by_k_num_griddy1_test<T: Copy + PartialEq + Debug>(v: Vec<T>, r: Vec<T>, k: usize) {
        let mut vx = v.clone();
        left_rotation_by_k_num_griddy1(&mut vx, k);
        assert_eq!(vx, r)
    }

    #[test_case(vec![0], vec![0],3)]
    #[test_case(vec![4,7,1,5,39,12],vec![5,39,12,4,7,1], 3)]
    #[test_case(vec![23,565,12,9,930,40,695,301,59,0,40,50],vec![40,695,301,59,0,40,50,23,565,12,9,930], 5)]
    fn left_rotation_by_k_num_griddy2_test<T: Copy + PartialEq + Debug>(v: Vec<T>, r: Vec<T>, k: usize) {
        let mut vx = v.clone();
        right_rotation_by_k_greedy_2(&mut vx, k);
        assert_eq!(vx, r)
    }

    #[test_case(vec![0], vec![0],3, true)]
    #[test_case(vec![5,39,12,4,7,1], vec![4,7,1,5,39,12], 3, true)]
    #[test_case(vec![23,565,12,9,930,40,695,301,59,0,40,50],vec![40,695,301,59,0,40,50,23,565,12,9,930], 5, false)]
    fn rotation_by_3_reversal_with_direction_test<T: Copy + PartialEq + Debug>(v: Vec<T>, r: Vec<T>, k: usize, direction: bool) {
        let mut vx = v.clone();
        rotation_by_3_reversal_with_direction(&mut vx, k, direction);
        assert_eq!(vx, r)
    }
}
