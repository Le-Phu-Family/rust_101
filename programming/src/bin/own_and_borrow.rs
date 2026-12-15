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

// fn main() {
//     let x = 5;
//     let y = 10;
//     let c = &y;

//     if *c >= x {
//         println!("The value of c is: {}", c);
//     } 
// }



// // ====== Lifetime =======

// fn getlonger_v1<'a>(x: &'a str, y:&'a str) -> &'a str {
// 	if x.len() > y.len() { x } else { y }
// }

// fn getlonger_v2(x: &str, y: &str) -> String {
// 	if x.len() > y.len() { x.to_string() } else { y.to_string() }
// }

// fn find<'a, 'b>(txt: &'a str, pat: &'b str) -> &'a str {
//     if let Some(idx) = txt.find(pat) {
//         &txt[idx..]
//     } else {
//         txt
//     }
// }

 
// fn main() {
// 	let string1: String = String::from("I am Ethan");
// 	let string2: String = String::from("Ethan");
	
// 	let r1: &str = getlonger_v1(string1.as_str(), string2.as_str()); // as_str() returns &str type 
// 	println!("The longer: \"{}\"", r1);
//     // drop(string2);
//     // println!("The longer: \"{}\"", r1);
//     // result have panic! about lifetime 

//     let r2: String = getlonger_v2(string1.as_str(), string2.as_str());
//     println!("The longer: \"{}\"", r2);
//     // drop(string2);
//     // println!("The longer: \"{}\"", r2);
//     // result have no panic! about lifetime because r2 is String type, it owns the value and not reference to the value

//     let r3: &str = find(string1.as_str(), string2.as_str());
//     println!("The found: \"{}\"", r3);

// }



// ===== Copy vs CLone =====

// #![allow(unused_variables)]
// #![allow(dead_code)]

// #[derive(Debug)]
// struct MPoint { x: i32, y: i32 }

// // Lưu ý: khi khai báo hành vi Copy thì cũng phải khai báo hành vi Clone, 
// // vì Copy là một dạng đặc biệt của Clone, nhưng không phải tất cả các kiểu dữ liệu đều có thể Copy được, 
// // ví dụ như String, Vec, HashMap,... thì không thể Copy được mà chỉ có thể Clone được.
// #[derive(Debug, Clone, Copy)] // áp dụng thuộc tính hành vi Copy
// struct CPoint { x: i32, y: i32 }

// #[derive(Debug, Clone)]
// struct ComplexPoint { x: i32, y: i32, used: i32, val: Vec<i32>, des: String }


// fn main() {
//     let p1 = MPoint { x: 10, y: 20 };
//     let p2 = p1; // p1 is moved to p2, p1
//     // println!("p1: {:?}", p1); // error: borrow of moved value: `p1`      

//     let cp1 = CPoint { x: 10, y: 20 };
//     // let cp2: CPoint = cp1; // cp1 is copied to cp2 (đã tạo bản sao)
//     let cp2 = cp1.clone(); // cũng có thể dùng clone() để tạo bản sao
//     println!("cp1: {:?}", cp1); // ok, cp1 is still valid
//     println!("cp2: {:?}", cp2); // ok, cp2 is valid

//     let cp3 = ComplexPoint { x: 10, y: 20, used: 1, val: vec![1, 2, 3], des: String::from("Complex Point") };
//     let cp4 = cp3.clone(); // cp3 is cloned to cp4
//     println!("cp3: {:?}", cp3); // ok, cp3 is still valid
//     println!("cp4: {:?}", cp4); // ok, cp4 is valid
//     // tóm lại, vì Vector và String được tạo trên heap, nên khi clone thì sẽ tạo ra một bản sao mới trên heap, 
//     // còn nếu chỉ copy thì sẽ chỉ copy địa chỉ của heap, dẫn đến việc khi cp3 bị drop thì cp4 cũng bị ảnh hưởng
// }

/* 
- Đối với các kiểu có dùng Heap thì đều dùng hành vi CLone
- Cấp phát bộ nhớ, truy xuất và giải phóng bộ nhớ nên Clone sẽ tốn nhiều thời gian và tốc độ hơn Copy
- Clone có  thể định nghĩa lại hành vi của nó
*/

#![allow(unused_variables)]
#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
struct CopyStruct { x: i32, y: i32 }

#[derive(Debug, Clone)]
struct CloneStruct { v: Vec<i32> }

fn main() {
    let cps: [CopyStruct; 1000] = 
        std::array::from_fn(|_| CopyStruct { x: 100, y: 100 });

    let cls: [CloneStruct; 1000] = 
        std::array::from_fn(|_| CloneStruct { v: vec![100, 100] });

    let copytime: std::time::Duration;
    let clonetime: std::time::Duration;

    {
        let start = std::time::Instant::now();
        let cls_1 = cls.clone();
        clonetime = start.elapsed();
    }
    {
        let start = std::time::Instant::now();
        let cps_1 = cps;
        copytime = start.elapsed();
    }

    println!("Copy time: {:?}", copytime);
    println!("Clone time: {:?}", clonetime);
}

