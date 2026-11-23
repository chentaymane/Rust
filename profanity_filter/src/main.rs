pub fn check_ms(message: &str) -> Result<&str, &str> {
   if message.contains("stupid") ||  message.chars().count() ==0 {
        return    Err("ERROR: illegal") 
    }
    Ok(message)

}
