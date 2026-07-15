//Functions
// Entry point
// an function / variables should be written in snake
// snake case: hello_world
// kebab case: hello-world
fn main() {
    hello_world();
    tell_height(182);
    human_id("Kuba", 18, 184.6);
    let _x = {
        let price = 5;
        let qty = 10;
        price * qty
    };
    println!("Resoults is: {}", _x);
    //add(4, 6);
    let y = add(4,6);
    println!("Value of y is: {}", y);
    println!("Value from function add is: {}", add(4,6));

    // Calling BMI function

    let weight = 68.2;
    let height = 1.84;
    let bmi = calculate_bmi(weight, height);
    println!("My Bmi is: {:.2}", bmi)
}

//Hoisiting - can call function anywhere in your code
fn hello_world() {
    println!("Hello, Rust!");
}

// you can insert input values
fn tell_height(height: u32){
    println!("My height is {}", height);
}

// you can insert more then one value
fn human_id(name: &str, age: u32, height: f32){
    println!("MY name is {}, I am {} years old, and my height is {} cm.", name, age, height);
}

//function retourns values
fn add(a: i32, b: i32) -> i32{
    a + b
}

//Expresioms and statements
//Expression: Anything that returns a value.
//Statement: Anything that does not return a value.
//Almost all statements in Rust end with ;


//Expressions:
//------------
//5,true & false, add(3,4), if condition {value1} else {value2}, ({code})

//Statements:
//let y = let x = 10;
// 1 Variable declarations: let x = 5;
// 2 Function definitions: fn foo() {}
// 3 Control flow statements: if condition { /* code */} else {/* code */}, while condition {/* code */}, etc.

//Final example
//BMI = weight(kg)/height(m)^2

fn calculate_bmi(weight_kg: f64, height_m: f64) -> f64 {
    weight_kg / (height_m * height_m)
}