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
/*
Có ba thành phần quan trọng:
type Item	Kiểu dữ liệu của mỗi phần tử iterator tạo ra
&mut self	Iterator cần thay đổi trạng thái nội bộ
Option<Self::Item>	Trả về Some(item) hoặc None
*/

/*
- iter() - trả về iterator tham chiếu đến các phần tử
- iter_mut() - trả về iterator tham chiếu mutable đến các phần tử
- into_iter() - trả về iterator sở hữu các phần tử, tiêu thụ bộ sưu tập và trả về các phần tử
*/




// fn main() {
//     // let data = vec![( || (0..=10).collect::<Vec<i32>>())()];
//     let data = (0..=10).collect::<Vec<i32>>();
//     // println!("{:?}", data);


//     let result: Vec<_> = data.iter()
//         .filter(|x| *x % 2 == 0)
//         .map(|x| x * x)
//         .filter(|x: &i32| *x < 50)
//         // .take_while(|x: &i32| *x < 50)
//         .collect();
//     println!("{:?}", result);
// }


// fn main() {
//     let numbers = vec![10, 20, 30];

//     let mut iter = numbers.iter();

//     println!("{:?}", iter.next()); // Some(10)
//     println!("{:?}", iter.next()); // Some(20)
//     println!("{:?}", iter.next()); // Some(30)
//     println!("{:?}", iter.next()); // None
    
// }

// fn main() {
//     let numbers = vec![1, 2, 3, 4, 5, 6];

//     // Bình phương các số 
//     let r1 = numbers.iter()
//         .map(|&x: &i32| x.pow(2))
//         .collect::<Vec<i32>>();
//     println!("{:?}", r1); // Output: [1, 4, 9, 16, 25]

//     // Lọc và tính tổng các số chẵn
//     let r2 = numbers.iter()
//         .filter(|&&x: &&i32| x % 2 == 0)
//         .sum::<i32>();
//     println!("{:?}", r2); // Output: 12
// }

fn second_largest(numbers: &[i32]) -> Option<i32> {
    let largest = numbers.iter().copied().max()?;

    numbers
        .iter()
        .copied()
        .filter(|&x| x < largest)
        .max()
}

fn main() {
    let numbers = vec![12, 45, 89, 89, 23];

    match second_largest(&numbers) {
        Some(value) => println!("Second largest: {value}"),
        None => println!("No second largest number"),
    }

    // chuyển đổi từ Vec<String> sang Vec<i32> với filter_map
    let numbers2 = vec!["12", "abc", "30"];

    let parsed_numbers: Vec<_> = numbers2
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect();

    println!("Parsed numbers: {:?}", parsed_numbers);

    let numbers3 = vec![10, 20, 30];

    let r4: Vec<i32> = numbers3.iter()
        .scan(0 ,|acc, &x| {
            *acc += x;
            Some(*acc)
        })
        .collect();
    println!("Running sum: {:?}", r4);
}

