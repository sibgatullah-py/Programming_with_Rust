// Rust has the number PI (3.14159...) built in. To use it, write use std::f64::consts::PI; at the top of your program.

use std::f64::consts::PI;

fn main(){

    let radius: f64 = 3.1;

    let area: f64 = PI*radius*radius;

    println!("Area of the circle: {}", area);
}
