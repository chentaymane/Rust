pub fn delete_and_backspace(s: &mut String) {

    let mut rslt :String = String::new() ;
    let mut skip : u8 = 0 ;
    for c in s.chars() {
        if skip > 0 && c != '-' && c != '+' {
            skip = skip -1  ;
            continue
        }
        if c == '-' {
            rslt.pop() ;
            continue
        }else if c == '+' {
            skip = skip +1 ;
            continue;
        }
        rslt.push(c) ;
    }

    *s = rslt
}

pub fn do_operations(v: &mut [String]) {
    
    for c in v {
        let mut temp :i32 = 0 ;
        if c.contains('+') {
           let splt= c.split('+') ;
            for i in splt {
                temp = temp + i.parse::<i32>().unwrap() ;

            }
            *c = temp.to_string();
        }else if c.contains('-') {
           let splt= c.split('-') ;
            for i in splt {
                temp =  i.parse::<i32>().unwrap()- temp  ;

            }
            temp = -temp ;
           *c = temp.to_string();
        }
        
    }
   

}

// fn main() {
//     let mut a = "bpp--o+er+++sskroi-++lcw".to_owned();
//     let mut b = [
//         "2+2".to_owned(),
//         "3+2".to_owned(),
//         "10-3".to_owned(),
//         "5+5".to_owned(),
//     ];

//     delete_and_backspace(&mut a);
//     do_operations(&mut b);

//     println!("{:?}", (a, b));
// }