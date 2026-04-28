fn main() {
    // let x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // println!("The value of x is: {x}");
    // This will return an ERROR!! Because X is NOT mutable\

    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
    // This one works!

    // Constants
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

    // Shadowing
    let x = 5;
    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
        // X is now shadowed to the value 12
    }
    // the value x has returned back to 6. 
    println!("The value of x in the outer scope is {x}");

    let spaces = "    "
    let spaces = spaces.len() // This spaces shadows the previous spaces which was a string. 

    // =========== Data Types ==============
    let guess: u32 = "42".parse().expect("Not a number!");

    // Scalar type represents a single value. Integers, Floats, Booleans, and Characters.
    // Integer: i for signed, u for unsigned, number = bit size. So i8 will be signed, 8-bit sized.
    // Float: f32 / f64, default is f64.
    // I wont go deep into numeric operations +, -, *, /, %
    // Character: 4 bytes in size, represents unicode scalar value 
    let c = 'z';
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';

    // Compound Types can group multiple values into one type. Tuples and Arrays
    // Tuple: 
    let tup: (i32, f32, u8) = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!("The value of y is {y}");
    // or
    let five_hundred = tup.0; // Accessing elements using dot notation
    // Arrays:
    let a = [1, 2, 3, 4, 5, 6];
    let months = ["January", "February", "March", "April", "May", "June", "July",
              "August", "September", "October", "November", "December"];
    // Accessing elements in array is the same as C

}
