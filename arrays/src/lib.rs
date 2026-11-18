pub fn sum(a: &[i32]) -> i32 {
    let mut size : i32 = 0 ;
    for e in a.iter() {
        size = size +e  ;
    }
    size
}

pub fn thirtytwo_tens() -> [i32; 32] {
    let  arr : [i32;32] = [10; 32] ;
    arr
}



// fn main() {
//     let a = [0 ; 10];
//     let b = [0 ; 32];

//     println!("The sum of the elements in {:?} is {}", a, sum(&a));
//     println!("The sum of the elements in {:?} is {}", b, sum(&b));
//     println!(
//         "Array of {} elements filled with 10 = {:?}",
//         thirtytwo_tens().len(),
//         thirtytwo_tens()
//     );
// }