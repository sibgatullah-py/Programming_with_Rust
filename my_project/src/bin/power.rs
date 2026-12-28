fn main(){

    // To raise a number to power, use pow() method for ingtegers and powi() method for floating point.

    let base: i32 = 2;
    println!("Power of cube {}", base.pow(3));

    let flat: f64 = 3.2;
    println!("Square of float {}",flat.powi(2));
}