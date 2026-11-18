use std::collections::HashMap;
pub fn is_permutation(s1: &str, s2: &str) -> bool {
    
    str_to_map(s1) == str_to_map(s2)
}

pub fn str_to_map(s : &str)-> HashMap<char,usize> {
    let mut res : HashMap<char,usize> = HashMap::new() ;
    for c in s.chars(){
        
        if !res.contains_key(&c) {
            res.insert(c, 1) ;
            continue;
        }
        let mut count : usize = *res.get(&c).unwrap();
        res.insert(c, count +1 );
    }


    res
}


fn main() {
    let word = "thought";
    let word1 = "thougth";

    println!(
        "Is {:?} a permutation of {:?}? = {}",
        word,
        word1,
        is_permutation(word, word1)
    );
}