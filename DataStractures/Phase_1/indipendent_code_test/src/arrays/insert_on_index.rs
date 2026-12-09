pub fn insert_element_on_index<T>(i: usize, arr: &mut [Option<T>], item: T) { arr[i] = Some(item); }

pub fn find_empty_elements_<T>(arr: &[Option<T>]) -> Option<usize> { Some(arr.iter().filter(|x| x.is_none()).count()) }
