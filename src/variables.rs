use core::borrow;


pub fn lesson_1() {
    let name = "Alice";
    let age: i8 = 32;
    let height: f64 = 5.9;

    print!("Name: {}, Age: {}, Height: {}", name, age, height);
}

pub fn lesson_2() {
    let name = "Bob";
    let borrow_name: &&str = &name;
    println!("Borrowed name: {}", borrow_name);

    let mut age = 25;
    let mutable_borrow_age: &mut i32 = &mut age;
    *mutable_borrow_age = 30;
    print!("-------------------------\n");

    println!("age: {}", mutable_borrow_age);
    println!("Mutable borrow age: {}", mutable_borrow_age);

    print!("------------------------\n");
    let height: f64 = 6.1;
    let multiple_reference_1: &f64 = &height;
    let multiple_reference_2: &f64 = &height;

    println!("Multiple references to height 1: {}", multiple_reference_1);
    println!("Multiple references to height 2: {}", multiple_reference_2);
}

pub fn main() {
    lesson_1();
    println!("\n--------------------\n");
    lesson_2();
}
