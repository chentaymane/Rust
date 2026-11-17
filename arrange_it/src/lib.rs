use std::collections::HashMap;

pub fn arrange_phrase(phrase: &str) -> String {
    let words = phrase.split(' ') ;
    let mut result :String = String::new() ;
    let mut map = HashMap::new() ;
    for w in words {
        for (i,c) in w.chars().enumerate() {
            if c.is_numeric() {
                let  mut word = w.to_string() ;
                word.remove(i);

               map.insert(c.to_digit(10).unwrap() as usize,word) ;
               break
            }
        }
        
    }

    for i in 0..map.len(){
        result.push_str(map.get(&(i+1)).unwrap()) ;
        result.push(' ');
        
    }
    result.pop() ;
   

    result
}


// fn main() {
//     println!("{}", arrange_phrase("is2 Thi1s T4est 3a"));
// }