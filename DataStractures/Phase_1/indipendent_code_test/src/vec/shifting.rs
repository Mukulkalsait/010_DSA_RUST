//  G: Goals:
//
// | Exercise | What you must implement                                           |
// | -------- | ----------------------------------------------------------------- |
// | 6        | Shift all elements right by one position                          |
// | 7        | Shift all elements left by one position                           |
// | 8        | Shift right while preserving the original last element separately |
// | 9        | Shift left while preserving the original first element separately |

pub fn shift_left_one<T>(vec: &mut Vec<T>, val: T) -> Option<T> {
    if vec.is_empty() {
        return None;
    }
    vec.push(val);
    let x = vec.remove(0);
    Some(x)
}

pub fn shift_left_one_iter<T: Default>(vec: &mut [T], val: T) -> Option<T> {
    // Automaticaly handeled enen if we dont impliment hree. Y:
    // if vec.len() < 2 {
    //     if vec.is_empty() {
    //         return None;
    //     }
    //     let x = std::mem::take(&mut vec[0]);
    //     vec[0] = val;
    //     return Some(x);
    // }

    if vec.is_empty() {
        return None;
    }

    let first = std::mem::take(&mut vec[0]);
    for i in 0..vec.len() - 1 {
        vec[i] = std::mem::take(&mut vec[i + 1]);
    }
    vec[vec.len() - 1] = val;
    Some(first)
}

pub fn shift_right_one<T>(vec: &mut Vec<T>, val: T) -> Option<T> {
    if vec.is_empty() {
        return None;
    }
    let last = vec.pop();
    vec.insert(0, val);
    last
}

pub fn shift_right_one_iter<T: Default>(vec: &mut [T], val: T) -> Option<T> {
    if vec.is_empty() {
        return None;
    }
    let last = std::mem::take(&mut vec[vec.len() - 1]);
    for i in (0..vec.len() - 1).rev() {
        vec[i + 1] = std::mem::take(&mut vec[i]);
    }
    vec[0] = val;
    Some(last)
}

pub fn shirt_right_one_iter_drop<T: Default>(vec: &mut [T], val: T) {
    let x = std::mem::take(&mut vec[vec.len() - 1]);
    std::mem::drop(x);
    for i in (0..(vec.len() - 1)).rev() {
        vec[i] = std::mem::take(&mut vec[i + 1]);
    }
    vec[0] = val;
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;

    use test_case::test_case;

    use super::*;

    #[test_case( vec![12, 4, 3, 0, 5, 9, 4] , vec![4, 3, 0, 5, 9, 4, 32] , 32 , 12)]
    #[test_case(vec![0], vec![23], 23, 0)]
    fn shift_left_one_test<T: Eq + PartialEq + Debug>(vec_x: Vec<T>, rev: Vec<T>, val: T, ret: T) {
        let mut vec1 = vec_x;
        let ret_x = shift_left_one(&mut vec1, val);
        assert_eq!(ret_x.unwrap(), ret);
        assert_eq!(vec1, rev);
    }

    #[test_case( vec![12, 4, 3, 0, 5, 9, 4] , vec![4, 3, 0, 5, 9, 4, 32] , 32 , 12)]
    #[test_case(vec![0], vec![23], 23, 0)]
    fn shift_left_one_test_iter<T: Eq + PartialEq + Debug + Default>(vec_x: Vec<T>, rev: Vec<T>, val: T, ret: T) {
        let mut vec1 = vec_x;
        let ret_x = shift_left_one_iter(&mut vec1, val);
        assert_eq!(ret_x.unwrap(), ret);
        assert_eq!(vec1, rev);
    }

    #[test_case(vec![12,3,5,7,22,54], vec![99,12,3,5,7,22], 99, 54)]
    #[test_case(vec![0], vec![23], 23, 0)]
    fn shift_right_one_test<T: Eq + PartialEq + Debug>(vec: Vec<T>, res: Vec<T>, val: T, ret: T) {
        let mut v = vec;
        let ret_x = shift_right_one(&mut v, val);
        assert_eq!(ret_x.unwrap(), ret);
        assert_eq!(v, res);
    }

    #[test_case(vec![12,3,5,7,22,54], vec![99,12,3,5,7,22], 99, 54)]
    #[test_case(vec![0], vec![23], 23, 0)]
    fn shift_right_one_test_iter<T: Eq + PartialEq + Debug + Default>(vec: Vec<T>, res: Vec<T>, val: T, ret: T) {
        let mut v = vec;
        let ret_x = shift_right_one_iter(&mut v, val);
        assert_eq!(ret_x.unwrap(), ret);
        assert_eq!(v, res);
    }

    #[test_case(vec![12,3,5,7,22,54], vec![99,12,3,5,7,22], 99)]
    #[test_case(vec![0], vec![23], 23)]
    fn shift_right_one_iter_test<T: Eq + PartialEq + Debug + Default>(vec: Vec<T>, res: Vec<T>, val: T) {
        let mut v = vec;
        shift_right_one_iter(&mut v, val);
        assert_eq!(v, res);
    }
}
