#[derive(Debug, PartialEq)]
pub struct CipherError {
    pub expected: String 
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut res : String =String::new() ;
    
    for c in original.chars() {
        if c.is_ascii_alphabetic(){
            if c.is_ascii_lowercase() {
                res.push((('a' as u8)+(('z' as u8 )-(c as u8))) as char );
                continue;
            }else {
                 res.push((('A' as u8)+(('Z' as u8 )-(c as u8))) as char );
                continue;
            }
        }
        res.push(c);
    }
   
    if &res != ciphered {
       return  Err(CipherError {
            expected : res
        }) ;
    }

    Ok(())
} 