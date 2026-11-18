use std::collections::HashMap;

pub fn word_frequency_counter<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    let mut map : HashMap<&str,usize> = HashMap::new() ;
    
    for w in words{
        if !map.contains_key(w) {
            map.insert(w, 1 as usize) ; 
            continue  
        }
        let valut : usize = *map.get(w).unwrap() ;
        map.insert(w,valut+1 );

    }

    map


}

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
    let mut  count :usize = 0 ;
    for _ in frequency_count.keys() {
        count = count + 1  ;
    }


    count

}


const SENTENCE: &str = "this is a very basic sentence with only a few repetitions. once again this is very basic but it should be enough for basic tests";

fn main() {
    let words = SENTENCE.split_ascii_whitespace().collect::<Vec<_>>();
    let frequency_count = word_frequency_counter(&words);

    println!("{:?}", frequency_count);
    println!("{}", nb_distinct_words(&frequency_count));
}