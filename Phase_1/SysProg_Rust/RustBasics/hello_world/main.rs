fn main(){ // This is similar to int main() in C
    println!("Hello World!");
    // println! calls a Rust macro, if it had called a function, it would be println
    // Rust macros are a way to write code that generates code to extend Rust syntax
    // For now, using a "!" means you're calling a macro instead of a normal function.

    // To run: Compile = rustc main.rs
    // then do "./main"
}