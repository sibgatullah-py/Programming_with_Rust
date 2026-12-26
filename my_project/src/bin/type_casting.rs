fn main(){
    let total = 7;
    let count = 2;

    println!("Without casting: {}",total/count);

    let average = total as f64 / count as f64;
    println!("With casting: {}",average);
}