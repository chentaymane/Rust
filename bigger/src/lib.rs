use std::collections::HashMap;


pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let mut big : i32 = 0 ;
    for v in h.values() {
        if *v > big {
            big = *v ;
        }
    }

big

}



fn main() {
    let hash = HashMap::from_iter([
        ("Daniel", 122),
        ("Ashley", 333),
        ("Katie", 334),
        ("Robert", 14),
    ]);

    println!(
        "The biggest of the elements in the HashMap is {}",
        bigger(hash)
    );
}