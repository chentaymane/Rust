use core::f64;
use std::{f64::consts::PI};

#[derive(Debug, Clone, Copy)]


pub struct Point(pub f64 , pub f64);

impl Point {
    pub fn distance(&self , b : Self)-> f64 {
        let dx = b.0 - self.0 ;
        let dy =b.1 - self.1 ;

       ((dx*dx)+(dy*dy)).sqrt()

    }
}

#[derive(Debug, Clone, Copy)]

pub struct Circle {
	pub center : Point ,
	pub radius : f64
}

impl Circle {
    pub fn new (x : f64 , y : f64 , r : f64) -> Self{
        Self { center: Point(x,y), radius: r }

    }

    pub fn diameter(&self) -> f64 {
        2.0 *self.radius 
    }
       pub fn area(&self) -> f64 {
        PI*(self.radius*self.radius)
    }
  
    pub fn   intersect(&self , c : Circle) -> bool {
        self.center.distance(c.center)<= self.radius + c.radius

    }
}




// fn main() {
//     let circle = Circle::new(500.0, 500.0, 150.0);
//     let circle1 = Circle {
//         center: Point(80.0, 115.0),
//         radius: 30.0,
//     };
//     let point_a = Point(1.0, 1.0);
//     let point_b = Point(0.0, 0.0);
//     println!("circle = {:?} area = {}", circle, circle.area());
//     println!("circle = {:?} diameter = {}", circle, circle.diameter());
//     println!("circle1 = {:?} diameter = {}", circle1, circle1.diameter());
//     println!(
//         "circle and circle1 intersect = {}",
//         circle.intersect(circle1)
//     );

//     println!(
//         "distance between {:?} and {:?} is {}",
//         point_a,
//         point_b,
//         point_a.distance(point_b)
//     );
// }