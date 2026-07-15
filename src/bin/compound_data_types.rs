// Compound Data Types
// arrays, tuples, slices, and strings (slice string)

// Arrays
fn main(){
    let numbers: [i32; 5] = [1,2,3,4,5];
    println!("Number Array: {:?}", numbers);
    
    let fruits: [&str; 3] = ["Apple", "Banana", "Orange"];
    println!("Fruits Array: {:?}", fruits);
    println!("Fruits Array 1st element: {}", fruits[0]);
    println!("Fruits Array 2st element: {}", fruits[1]);
    println!("Fruits Array 3st element: {}", fruits[2]);
    // /////////////////////////////////////////////

    // Tuples
    let human: (String, i32, bool) = ("Alice".to_string(), 30, false);
    println!("Human Tuple: {:?}", human);

    let my_mix_tuple = ("kratos", 23, true, [1,2,3,4,5]);
    println!("My Mix Tuple: {:?}", my_mix_tuple);

    // Slices
    let numbers_slices: &[i32] = &[1, 2, 3, 4, 5];
    println!("Numbers Slice: {:?}", numbers_slices);

     let animal_slices: &[&str] = &["Lion", "Tiger", "Bear"];
    println!("Animal Slice: {:?}", animal_slices);

    let book_slices: &[&String] = &[&"IT".to_string(), &"Harry Potter".to_string(), &"ZEN".to_string()];
    println!("Book Slices: {:?}", book_slices);

    // String Vs String Slices (&str)
    // String [growable, mutable, owned string type]
    let mut stone_cold: String = String::from("Hell, ");
    stone_cold.push_str("Yeah!");
    println!("Stone Cold Says: {}", stone_cold);
    
    //B- &str (String Slice)
    let string: String = String::from("Hello, world!");
    let slice: &str = &string[0..5];
    println!("Slice Value: {}", slice);
}