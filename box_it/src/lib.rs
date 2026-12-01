
pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
let mut res : Vec<Box<u32>> = vec![] ;

        for w in s.split_whitespace() {
            if w.ends_with("k"){
                res.push(Box::new((w.trim_end_matches("k").parse::<f64>().unwrap() * 1000.0  ).round() as u32)) ;
            }else {
                res.push(Box::new(w.parse::<f64>().unwrap() as u32)) ;
            }
        } 
    res

}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut res : Vec<u32>  = vec![] ;
   for i in a {
        res.push(*i)
   }
   res
}
use std::mem;


fn main() {
    let s = "5.5k 8.9k 32".to_owned();

    let boxed = parse_into_boxed(s);
    println!("Element value: {:?}", boxed[0]);
    println!("Element size: {:?} bytes", mem::size_of_val(&boxed[0]));

    let unboxed = into_unboxed(boxed);
    println!("Element value: {:?}", unboxed[0]);
    println!("Element size: {:?} bytes", mem::size_of_val(&unboxed[0]));

   // As with everything related to regular Rust memory management, both the `Vec` and the `Box`es will be properly dropped when out of scope and freed, ensuring no leaks
}