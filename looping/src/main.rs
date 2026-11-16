use std::io;

fn main () {

    let mut count = 0 ;
    loop {
        let mut input = String::new();
        count+=1 ;
        println!( "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");
        io::stdin().read_line(&mut input);
        if input.trim() != "The letter e" {
            continue;
        }else {
            println!("Number of trials: {}", count);
            break;
        }
    }
}

