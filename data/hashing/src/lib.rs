use std::collections::HashMap;
pub fn mean(list: &[i32]) -> f64 {
    let mut s : i32 = 0 ;
    for i in list.iter() {
        s = s+ *i ;
    }
    
    s as f64 /list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut arr : Vec<i32> = list.to_vec() ;  
    arr.sort();

    if arr.len() % 2 != 0 {
        return arr[arr.len()/2]
    }
    (arr[(arr.len()/2)-1] + arr[(arr.len()/2)])/2
}

pub fn mode(list: &[i32]) -> i32 {
    let mut map : HashMap<i32,i32> = HashMap::new() ;
    let mut big : i32 = 0 ;
    let  mut key : i32 = 0 ;
    for i in list.iter() {
        if !map.contains_key(i) {
            map.insert(*i, 0) ;
            continue;
        }
        let  count : i32 = *map.get(&i).unwrap();
        map.insert(*i, count +1 );
    }
    
    for (k,v) in map{
        if v > big {
            big = v ;
            key = k
        }
    }

   key
 
}

fn main() {
    let v = [4, 7, 5, 2, 5, 1, 3];

    println!("mean {}", mean(&v));
    println!("median {}", median(&v));
    println!("mode {}", mode(&v));
}