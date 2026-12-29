fn main(){
    let day = 4;

    // multiple values can be matched using | operator
    match day {
        1|2|3|4|5 => println!("Weekday"),
        6|7 => println!("Off day"),
        _ => println!("invalid input"),
    }
}