// src/main.rs

unsafe extern "C" {
    fn add(a: i32, b: i32) -> i32;
}

fn main() {
    let sum = unsafe { add(3, 5) };
    println!("3 + 5 = {}", sum);
}
