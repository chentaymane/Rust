pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    
    let  b : f64 =f64::from(c) ;
     (c, b.exp(),b.abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut str :String = String::new() ;
      for i in a.split(' ') {
        
            let temp :f64 = i.parse().unwrap() ;
            str.push_str(&temp.exp().to_string());
            str.push(' ');
        
      }
      str.pop() ;
      (a,str)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut r:Vec<f64> = vec![] ;
    for c in &b {
        let temp :f64 = f64::from(*c) ;
        r.push(temp.abs().ln());
    }
    (b , r)

}



// fn main() {
//     let a = "1 2 4 5 6".to_owned();
//     let b = vec![1, 2, 4, 5];
//     let c = 0;

//     println!("{:?}", nbr_function(c));
//     println!("{:?}", vec_function(b));
//     println!("{:?}", str_function(a));
// }