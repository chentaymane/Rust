pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut result : Vec<String> = vec![] ;
    for c in names {
        let splits = c.split(' ') ;
        let mut str = String::new() ;
        
        for s in splits {
            str.push(s.chars().next().unwrap());
            str.push('.');
            str.push(' ');
            
        }
        str.pop();
        result.push(str);
    }

    return  result;
}

// fn main() {
//     let names = vec!["Harry Potter", "Someone Else", "J. L.", "Barack Obama"];
//     println!("{:?}", initials(names));
// }

