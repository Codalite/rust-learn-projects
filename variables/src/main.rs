fn main() {
    // Variables and Mutability
    // let mut x=5;
    // println!("The value of th x is: {x}");
    // x=6;
    // println!("The value of x  is: {x}")

// ---------------------------------------------
// Declaring Constants Variable
// const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

// -----------------------------------------------
// Variable Shadowing

let x=5;
let x=x+1;
{
    let x=x*2;
    println!("The value of x  in the inner scope is: {x}");
}
println!("the value of x is: {x}");
}
