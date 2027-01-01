// The loop runs infinetly until it's breaked .

fn main(){
    let mut count: i32 = 0;
    loop{
        println!("Rust");
        if count == 10{
            break;
        }
        count+= 1;
    }

}