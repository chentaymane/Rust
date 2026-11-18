pub fn capitalize_first(input: &str) -> String {
    let mut result :String = String::new() ;  
    let mut first :bool = true  ;
    for i in input.chars(){
        
        if first {
            result.push(i.to_ascii_uppercase());
            first = false ; 
            continue;
        }

        result.push(i);
    }
    result

}

pub fn title_case(input: &str) -> String {
    let mut result :String = String::new() ;  
    let mut first :bool = true  ;
    for w in input.chars(){

        if first && !w.is_whitespace(){
            result.push(w.to_ascii_uppercase());
            first =false;
            continue
        }
        if w.is_whitespace(){
            first = true;
           
        }
        result.push(w);
           
        }
     
    result
}

pub fn change_case(input: &str) -> String {
     let mut result :String = String::new() ;  
    
    for i in input.chars(){
        
        if i.is_ascii_lowercase(){
            result.push(i.to_ascii_uppercase());
            continue;
        }else if i.is_ascii_uppercase(){
            result.push(i.to_ascii_lowercase());
            continue;
        }
         
    

        result.push(i);
    }
    result
}