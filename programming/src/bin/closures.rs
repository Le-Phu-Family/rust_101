#![allow(unused_variables)]
#![allow(dead_code)]

// fn main() {
//     let add = |x: i32, y: i32| x + y;
//     let mul = |x: i32, y: i32| x * y;

//     let outer: i32 = 100;

//     {
//         let inner: i32 = 200;
//         let fin = || inner * outer;
//         println!("{}", fin());
//     }

//     // let fout = || inner * outer; // error: cannot find value `inner` in this scope

//     println!("-------");
//     let mut n: i32 = 2025;
//     println!("n = {}", n);
//     let mut increase = || n += 1;

//     increase();
//     println!("n = {}", n);


//     println!("-------");
//     let s: String = String::from("Hello");
//     let take = move || println!("{}", s);

//     take();

//     println!("-------");
//     let rs = operation(100, 200, add);
//     println!("{}", rs);


// }

// fn operation<F>(x: i32, y: i32, op: F) -> i32 
// where F: Fn(i32, i32) -> i32 {
//     op(x, y)
// }    

// fn operation(x: i32, y: i32, op: impl Fn(i32, i32) -> i32) -> i32 
// {
//     op(x, y)
// }



// ===== Fn, FnMut, FnOnce =====

/*
- Fn() - &T - chỉ đọc, không sở hữu giá trị
- FnMut() - &mut T - đọc ghi, không sỡ hữu giá trị
- FnOnce() - T - lấy giá trị và chiếm ownership, chỉ có thể gọi 1 lần
*/

/*
fn main() {
    let value = String::from("I am Ethan");

    let print_value = || println!("{}", value);

    print_value();
    print_value();
    println!("=============");


    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        println!("Counter: {}", counter);
    };

    increment();
    increment();
    increment();
    println!("=============");

    let consume_message = move || {
        println!("Consumed message: {}", value);
    };

    consume_message(); 
    // consume_message(); // This will cause a compile-time error because the closure has already consumed the value

}
*/


// ===== Closures with Trait objects =====

/*
fn crerator_v1(i: i32) -> impl Fn(i32) -> i32 {
    move |x| x + i
}

fn creator_v2(op_type: &str) -> impl Fn(i32, i32) -> i32 {
    match op_type {
        "add" => |x, y| x + y,
        "multiply" => |x, y| x * y,
        "power" => |x: i32, y | x.pow(y as u32),
        _ => |x, _| x,
    }
}

// trường hợp khi chúng ta không biết có bao nhiêu ops -> kiểu dữ liệu động
// Instead of using static dispatch with impl Trait (impl Fn), 
//we have to use dynamic dispatch with trait objects (Box<dyn Fn...>).
fn creator_v3(op_type: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match op_type {
        "add" => Box::new(|x, y| x + y),
        "multiply" => Box::new(|x, y| x * y),
        "power" => Box::new(|x: i32, y | x.pow(y as u32)),
        _ => Box::new(|x, _| x),
    }
}

fn creator_v4(op_type: &str) -> Box<dyn Fn(i32, i32) -> (String, i32)> {
    match op_type {
        "add" => Box::new(|x, y| {
            let des = format!("add {} + {}", x, y);
            (des, x + y)
        }),
        "multiply" => Box::new(|x, y| {
            let des = format!("multiply {} * {}", x, y);
            (des, x * y)
        }),
        "power" => Box::new(|x: i32, y: i32| {
            let des = format!("power {} ^ {}", x, y);
            (des, x.pow(y as u32))
        }),
        _ => Box::new(|_ , _| ("Unknown".to_string(), 0)),
    }
}

fn main() {
    let add_one = crerator_v1(1);

    let operations = vec!["add", "multiply", "power", "unknown"];

    for op in &operations {
        let operation = creator_v2(op);
        let result = operation(5, 2);
        println!("Result of {} operation: {}", op, result);
    }


    let vec_ops_1: Vec<Box<dyn Fn(i32, i32) -> i32>> = vec![
        creator_v3(operations[0]),
        creator_v3(operations[1]),
    ];

    for op in vec_ops_1 {
        let result = op(5, 2);
        println!("Result of operation: {}", result);
    }

    let vec_ops_2: Vec<Box<dyn Fn(i32, i32) -> (String, i32)>> = vec![
        creator_v4(operations[0]),
        creator_v4(operations[1]),
    ];

    for op in vec_ops_2 {
        let (description, result) = op(5, 2);
        println!("{} = {}", description, result);
    }
}
*/


// ===== Iterations =====

fn main() {
    // let data = vec![( || (0..=10).collect::<Vec<i32>>())()];
    let data = (0..=10).collect::<Vec<i32>>();
    // println!("{:?}", data);


    let result: Vec<_> = data.iter()
        .filter(|x| *x % 2 == 0)
        .map(|x| x * x)
        .filter(|x: &i32| *x < 50)
        // .take_while(|x: &i32| *x < 50)
        .collect();
    println!("{:?}", result);
}

