pub fn bubble_sort(arr: &mut [i32]) {

    for a in 0..arr.len() {
         
        for i  in 0..arr.len()-1 {
         if arr[i] > arr[i+1] {
            arr.swap(i, i+1);
         }
    }
    }

}


fn main() {
    let mut v = [3, 2, 4, 5, 1, 7];
    let mut v_clone = v;

    bubble_sort(&mut v);
    println!("{:?}", v);

    v_clone.sort_unstable();
    println!("{:?}", v_clone);
}