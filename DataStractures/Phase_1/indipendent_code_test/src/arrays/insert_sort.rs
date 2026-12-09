pub fn sort_array_xxx_compair_n_insert_into_already_sorted_left<T: Ord + Copy>(arr: &mut [T]) {
    for start in 1..arr.len() {
        let current = arr[start];
        let mut window = start;

        while window > 0 && current < arr[window - 1] {
            arr[window] = arr[window - 1];
            window -= 1;
        }
        arr[window] = current;
    }
}

pub fn insert_sort_xxx_compair_n_insert_into_already_sorted_left_my<T: Ord + Copy>(arr: &mut [T]) {
    for start in 1..arr.len() {
        let current = arr[start];
        let mut insert_position = start;

        for i in (0..start).rev() {
            if current < arr[i] {
                arr[i + 1] = arr[i];
                insert_position = i;
            } else {
                break;
            }
        }
        arr[insert_position] = current;
    }
}

pub fn insert_sort_compari_and_sort_into_already_sorted_left<T: Ord + Copy>(arr: &mut [T]) {
    for start in 1..arr.len() {
        let current = arr[start];
        let mut window = start;

        for i in (0..window).rev() {
            if current < arr[i] {
                arr[i + 1] = arr[i];
                window = i; // instead of windows -=1;
            } else {
                break;
            }
        }
        arr[window] = current;
    }
}
