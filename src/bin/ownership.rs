// Ownership, Borrowing and References

// Ownership
//----------
// 1- Each value in Rust has a variable that,s its owner.
// 2- There can be only one owner at a time.
// 3- When owner gose out of scop, the value will be dropped.

//examples of each rule
// RULE 1
//-------------------------------------------
//fn main(){
//    let s1 = String::from("RUST");
//    let len = calculate_length(&s1);
//    println!("Length of '{}' is {}.", s1, len);
//}

//fn calculate_length(s: &String) -> usize{
//    s.len()
//}
//-------------------------------------------

// RULE 2
//-------------------------------------------
//fn main(){
//    let s1 = String::from("RUST");
//    let s2 = s1;

    //println!("{}", s1);
//    println!("{}", s2);
//}
//-------------------------------------------

// RULE 3
//-------------------------------------------
//fn main(){
//    let s1 = String::from("RUST");
//    let len = calculate_length(&s1);
//    println!("Length of '{}' is {}.", s1, len);
//}//s1 gose out of scope and its value will be dropped

//fn printloss(s: &String){
//    println!("{}", s1);
//}


//fn calculate_length(s: &String) -> usize{
//   s.len()
//}
//-------------------------------------------

fn main(){
    
}