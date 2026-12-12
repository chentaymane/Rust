pub fn number_logic(num: u32) -> bool {
    let mut temp = 0 ;
    for n in num.to_string().chars() {
        temp += n.to_digit(10).unwrap().pow((num.to_string().chars().count() )as u32) ;
    }
temp == num

}