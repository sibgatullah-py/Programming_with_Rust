fn main(){
    let text = "32";
    let number: i32 = text.parse().unwrap();
    let num = number * 2;
    println!("number: {}",num);
}