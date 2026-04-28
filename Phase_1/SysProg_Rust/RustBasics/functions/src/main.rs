fn main() {
    println!("Hello, world!");

    another_function(7);
    print_labeled_measurement(70, 'h');

    // Statements and Expressions
    //      Statements are instructions that perform some action and do not return a value.
    //      Expressions evaluate to a resultant value.

    let y = {
        let x = 3;
        x + 1
    }; // The value x that is 4 will be returned and put inside the vairable y. x+1 does not have a semicolon because it is an expression. If added semicolon, it will turn into a statement which does not return any value and will give error.
    println!("The value of y is {y}");

    // Function with return values (the function is at the bottom)
    let x = five();
    println!("The value of x is {x}");

    let x = plus_one(5);
    println!("The value of x is {x}");

    // Control Flow (If else)
    let number = 3;
    if number < 5 {
        println!("Condition is fulfilled");
    } else {
        println!("Condition is not fulfilled");
    }

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is {number}");

    // Returning values from loops
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The value of result is {result}");

    // While loops
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");

    // For loops
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }

    for number in (1..4).rev() {
        println!("{number}!");
    }
    println!("LIFTOFF!!!");
}

fn another_function(x: i32) {
    println!("The value of x is {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}")
}

// Functions with return values
fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
