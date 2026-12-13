// Rust outputs
// 
// fn main() {
//     /* 
// 	println!("Hello, world!");
// 	println!("I am Ethan");
// 	println!("I am learning Rust");
// 	print!("Hello World! \n ");
// 	print!("I will print on the same line."); 
// 	*/
// 	println!("Hello World!\nThis line was broken up!");
// }



// By default, variables in Rust cannot be changed after they are created:
// If you want to change the value of a variable, you must use the mut keyword (which means mutable/changeable):
// 
// fn main() {
// 	let mut x = 5;
// 	println!("Before: {}", x);
// 	x = 10;
// 	println!("After: {}", x);
// }


// Rust Data Types
// Basic data types in Rust are divided into different groups:
// Numbers - Whole numbers and decimal numbers (i32, u32, f64) -  u32 is an unsigned 32-bit integer (only positive values)
// Characters - Single letters or symbols (char) or (&str) for strings 
// Strings - Text, a sequence of characters (&str)
// Booleans - True or false values (bool)
// 
// fn main() {
// 	let name = "John";
// 	let age = 28;
// 	let is_admin = false;
// 	println!("Name: {}", name);
// 	println!("Age: {}", age);
// 	println!("Admin: {}", is_admin);
// }


// Rust Constants
// Constants are always immutable, and they must have a type annotation.
// You should uppercase the name of a constant with underscores separating words. Constants can be declared in any scope. such as MAX_SPEED, PI,. ..
// fn main() {
// 	const PI: f64 = 3.14159;
// 	println!("The value of PI is: {}", PI);
// }
// the differnce between a constant and a variable is that a constant's value cannot be changed at runtime, while a variable's value can be changed. 
// Constants are also always immutable, while variables can be mutable or immutable depending on how they are declared.

// fn main() {
// 	let age = 20;
// 	let can_vote = age >= 18;

// 	println!("Can vote? {can_vote}");

// 	let is_logged_in = true;

// 	if is_logged_in {
// 	println!("Welcome back!");
// 	} else {
// 	println!("Please log in.");
// 	}
// }


// The value from if and else must be the same type, don't mix types
// fn main() {
// 	let time = 20;
// 	let greeting: &str = if time < 18 { "Good day." } else { "Good evening." };
// 	println!("{}", greeting);
// 	}



// When you have many choices, using `match` is easier than writing lots of if...else.
// fn main() {
//   let day = 4;

//   match day {
//     1 => println!("Monday"),
//     2 => println!("Tuesday"),
//     3 => println!("Wednesday"),
//     4 => println!("Thursday"),
//     5 => println!("Friday"),
//     6 => println!("Saturday"),
//     7 => println!("Sunday"),
//     _ => println!("Invalid day."),
//   }
// }


// // mutable references 
// fn main() {
// 	let mut name = String::from("John");
// 	let name_ref = &mut name;
// 	name_ref.push_str(" Doe");

// 	println!("{}", name_ref); // John Doe
// }
// // NOTE: You can only have one mutable reference to a value at a time!

// use std::io;

// fn factorial(n: i64) -> i64 {
//     // Return the factorial of n
//     let mut r: i64 = 1;
//   	if n == 0 { r = 1; }
//   	else {
//       for i in 0..=n {
//     	r *= i;
//     };
//   	print!("{}! = {}", n, r);
//     };
// }

// fn main() {
//     let mut input = String::new();
//     io::stdin().read_line(&mut input).unwrap();
//     let num: i64 = input.trim().parse().unwrap();
//     println!("{}! = {}", num, factorial(num));
// }


// fn main() {
// 	let word = "ệ";
// 	println!("{}", word.len());
// 	println!("{}", word.chars().count());
// }
// Note: The len() method returns the number of bytes in a string, while the chars().count() method returns the number of characters in a string. In this case, the character "ệ" is represented by 3 bytes in UTF-8 encoding, so len() returns 3. However, it is only one character, so chars().count() returns 1.


// use std::collections::HashMap;
// fn main() {
//     let mut capital_cities = HashMap::new();

//     capital_cities.insert("England", "London");
//     capital_cities.insert("Germany", "Berlin");
//     capital_cities.insert("Norway", "Oslo");

//     if let Some(city) = capital_cities.get("England") {
//     println!("The capital of England is {}.", city);
//     } else {
//     println!("England is not in the map.");
//     }
// }


// use std::collections::HashSet;
// fn main() {
//     let mut fruits = HashSet::new();

//     fruits.insert("apple");
//     fruits.insert("banana");
//     fruits.insert("apple");

//     println!("The set has {:?} fruits.", fruits);
//     println!("The set has {} fruits.", fruits.len());
// }


// use std::collections::HashSet;

// fn main() {
//     let mut ethan = HashSet::new();
//     ethan.insert("chess");
//     ethan.insert("football");

//     let mut quynh = HashSet::new();
//     quynh.insert("game");
//     quynh.insert("football");

//     for hobby in ethan.intersection(&quynh) {
//         println!("Both Ethan and Quynh enjoy {}.", hobby);
//     }

//     println!("Hobbies in total: {}", ethan.union(&quynh).count());
// }

// fn main() {
//     let parsed_number = "42".parse::<f64>();

//     match parsed_number {
//         Ok(number) => println!("Số: {}", number),
//         Err(error) => println!("Parse thất bại: {}", error),
//     }
// }

// struct Person {
//     name: String,
//     age: u32,
// }

// impl Person {
//     fn can_vote(&self) -> bool {
//         self.age >= 18
//     }

//     fn have_birthday(&mut self) {
//         self.age += 1;
//     }
// }

// fn main() {
//     let mut person = Person {
//         name: String::from("Ethan"),
//         age: 20,
//     };

//     println!("Name: {}", person.name);
//     println!("Age: {}", person.age);
//     println!("Can vote? {}", person.can_vote());

//     person.have_birthday();
//     println!("Age after birthday: {}", person.age);
// }


// fn main() {
//     let good = "42".parse::<i32>();
//     let bad = "hello".parse::<i32>();

//     println!("{:?}", good); // Ok(42)
//     println!("{:?}", bad); // Err(ParseIntError { kind: InvalidDigit })
// }

// fn main() {
//     let s = String::from("hello");  // s comes into scope

//     takes_ownership(s);             // s's value moves into the function...
//                                     // ... and so is no longer valid here

//     let x = 5;                      // x comes into scope

//     makes_copy(x);                  // Because i32 implements the Copy trait,
//                                     // x does NOT move into the function,
//                               // so it's okay to use x afterward.

// } // Here, x goes out of scope, then s. However, because s's value was moved,
//   // nothing special happens.

// fn takes_ownership(some_string: String) { // some_string comes into scope
//     println!("{some_string}");
// } // Here, some_string goes out of scope and `drop` is called. The backing
//   // memory is freed.

// fn makes_copy(some_integer: i32) { // some_integer comes into scope
//     println!("{some_integer}");
// } // Here, some_integer goes out of scope. Nothing special happens.


// fn main() {
//     let _s1 = gives_ownership();        // gives_ownership moves its return
//                                        // value into s1

//     let s2 = String::from("hello");    // s2 comes into scope

//     let _s3 = takes_and_gives_back(s2); // s2 is moved into
//                                        // takes_and_gives_back, which also
//                                        // moves its return value into s3
// } // Here, s3 goes out of scope and is dropped. s2 was moved, so nothing
//   // happens. s1 goes out of scope and is dropped.

// fn gives_ownership() -> String {       // gives_ownership will move its
//                                        // return value into the function
//                                        // that calls it

//     let some_string = String::from("yours"); // some_string comes into scope

//     some_string                        // some_string is returned and
//                                        // moves out to the calling
//                                        // function
// }

// // This function takes a String and returns a String.
// fn takes_and_gives_back(a_string: String) -> String {
//     // a_string comes into
//     // scope

//     a_string  // a_string is returned and moves out to the calling function
// }

fn main() {
    let x = 5;
    let y = 10;
    let c = &y;

    if *c >= x {
        println!("The value of c is: {}", c);
    } 
}