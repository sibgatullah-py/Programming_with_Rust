fn main(){
    let age = 15;

    match age {
        0..=13 => println!("Child"),
        14..=17 => println!("Teenager"),
        _ => println!("Adult"),
    }
}