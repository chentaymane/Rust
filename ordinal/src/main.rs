pub fn num_to_ordinal(x: u32) -> String {
if x % 100 == 11 || x % 100 == 12 || x % 100 == 13 {
    return x.to_string()+"th" ;
} else if x % 10 == 1 {
    return x.to_string()+"st" ;
} else if x % 10 == 2 {
    return x.to_string()+"nd";
} else if x % 10 == 3 {
    return x.to_string()+"rd";
} 
    return x.to_string()+"th"
}
