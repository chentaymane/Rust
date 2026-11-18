use std::usize::MAX;

#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Light {
	pub alias: String,
	pub brightness: u8,
}

impl Light {
	pub fn new(alias: &str) -> Self {
        Self{
            alias : alias.to_string() ,
            brightness : 0
        }
	}
}

pub fn change_brightness(lights: &mut [Light], alias: &str, value: u8) {
   let index: usize = lights.iter().position(|i| i.alias == alias).unwrap_or( MAX) ;
   if index != MAX{
       lights[index].brightness = value 
   }
   
}


fn main() {
    let mut lights = ["living_room", "bedroom", "rest_room"].map(Light::new);

    println!("brightness = {}", lights[0].brightness);

    change_brightness(&mut lights, "living_room", 200);

    println!("new brightness = {}", lights[0].brightness);
}