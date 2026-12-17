// khi nào nên dùng Box<T>
// khi cần cấp phát bộ nhớ động cho dữ liệu lớn, để tránh stack overflow (> 8MB)
// Là cách tốt nhất để triển khai đệ quy hay kiểu LinkedList  


// fn main() {
//     struct Lh { data: Box<[i64; 1_001_000]> }
//     let _large_h = Lh { data: Box::new([0; 1_001_000]) };
//     // struct Lh { data: [i64; 1_001_000] }
//     // let _large_h = Lh { data: [0; 1_001_000] };
// }


// #[derive(Debug)]
// struct LinkedList {
//     value: i32,
//     next: Option<Box<LinkedList>>, // size is known at compile time, it store the pointer to the data on the heap
// }

// fn main() {
//     let list = LinkedList {
//         value: 1,
//         next: Some(Box::new(LinkedList {
//             value: 2,
//             next: Some(Box::new(LinkedList {
//                 value: 3,
//                 next: None,
//             })),
//         })),
//     };

//     println!("{:?}", list);
// }

// box<dyn Trait> - dùng khi muốn lưu trữ các kiểu dữ liệu khác nhau trong cùng 1 collection, nhưng các kiểu dữ liệu đó phải implement cùng 1 trait
/* 
fn main() {
    trait Shape {
        fn area(&self) -> f64;
    }

    struct Circle {
        radius: f64,
    }

    impl Shape for Circle {
        fn area(&self) -> f64 {
            std::f64::consts::PI * self.radius * self.radius
        }
    }

    struct Rectangle {
        width: f64,
        height: f64,
    }

    impl Shape for Rectangle {
        fn area(&self) -> f64 {
            self.width * self.height
        }
    }

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.0 }),
        Box::new(Rectangle { width: 3.0, height: 4.0 }),
    ];

    for shape in shapes.iter() {
        println!("Area: {}", shape.area());
    }
}
*/

// =======================
// === Cell<T>, RefCell<T>, OnceCell<T> ===
// =======================

/* 
use std::cell::Cell;

fn main() {
    let count = Cell::new(0);

    count.set(10);
    println!("{}", count.get()); // 10

    count.set(count.get() + 1);
    println!("{}", count.get()); // 11
} // Cell chỉ phù hợp với các kiểu dữ liệu Copy (kiểu đơn giản được lưu trên stack)
*/
/* 
#![allow(unused_variables)]
#![allow(dead_code)]

mod quick_compute {
    use std::cell::RefCell;
    use std::collections::HashMap;

    pub struct ExpensiveComputation {
        cache: RefCell<HashMap<String, Vec<u8>>>,
    }

    impl ExpensiveComputation {
        pub fn new() -> Self {
            ExpensiveComputation {
                cache: RefCell::new(HashMap::new()),
            }
        }

        pub fn compute(&self, input: &str) -> Vec<u8> {
            if let Some(result) = self.cache.borrow().get(input) {
                return result.clone();
            }
            // Không dùng Cell là vì Cell sẽ dùng Copy trait, sẽ không phù hợp với các kiểu dữ liệu phức tạp.
            // RefCell thì chỉ tham chiếu đến bộ nhớ 
            // lưu ý: sau đó cần clone() để trả về giá trị, vì RefCell không cho phép trả về tham chiếu ra ngoài
            // Tóm lại: Cell là lấy hẳn T ra ngoài, RefCell là lấy tham chiếu như Ref<T> hoặc RefMut<T> ra ngoài, nhưng không cho phép trả về tham chiếu ra ngoài, nên cần clone() để trả về giá trị

            // Simulate an expensive computation
            let result = self.expensive_computation(input);
            self.cache.borrow_mut().insert(input.to_string(), result.clone());
            result
        }

        fn expensive_computation(&self, input: &str) -> Vec<u8> {
            // Simulate an expensive computation
            std::thread::sleep(std::time::Duration::from_secs(2));
            input.as_bytes().to_vec()
        }

    }

}


use quick_compute::ExpensiveComputation;

fn main() {
    let c = ExpensiveComputation::new();

    let r1 = c.compute("test1"); println!("Result 1: {:?}", r1);
    let r2 = c.compute("test2"); println!("Result 2: {:?}", r2);   
    let r3 = c.compute("test1"); println!("Result 3: {:?}", r3); // Should be fast, cached result
}
*/


// OnceCell<T> - dùng để lưu trữ dữ liệu mà cho phép chỉ 1 lần ghi và nhiều lần đọc.
// phù hợp khi khởi tại cấu hình dự án như ví dụ sau (khởi tạo 1 lần và đọc nhiều lần)
/* 
#![allow(unused_variables)]
#![allow(dead_code)]

use std::cell::OnceCell;
use std::sync::{Arc}; // thread-safe, sử dụng trên nhiều thread

struct AppConfig {
    db_url: OnceCell<Arc<String>>,
    app_start: OnceCell<std::time::Instant>,
}

impl AppConfig {
    fn get_db_connection(&self) -> &Arc<String> {
        self.db_url.get_or_init(|| {
            // Simulate expensive database connection setup
            std::thread::sleep(std::time::Duration::from_secs(2));
            println!("DB connection established.");
            Arc::new("postgres://user:password@localhost/db".to_string())
        })
    }

    fn get_app_start_time(&self) -> &std::time::Instant {
        self.app_start.get_or_init(|| {
            println!("App start time recorded.");
            std::time::Instant::now()
        })
    }
}

fn main() {
    let config = AppConfig {
        db_url: OnceCell::new(),
        app_start: OnceCell::new(),
    };

    println!("DB connection: {}", config.get_db_connection());
    println!("App start time: {:?}", config.get_app_start_time());

    std::thread::sleep(std::time::Duration::from_secs(1));

    println!("DB connection: {}", config.get_db_connection());
    println!("App start time: {:?}", config.get_app_start_time());

    let dbc = config.get_db_connection();
    std::thread::scope( |s| 
        { s.spawn(|| {
            println!("DB connection in thread: {}", dbc);
        }); }
    )
}
*/


// =======================
// === Mutex<T>, RwLock<T> and OnceLock<T> ===
// =======================

/*
    Mutex<T> - là một cấu trúc dữ liệu cho phép truy cập đồng bộ (synchronized) đến dữ liệu chia sẻ giữa các thread.
    RwLock<T> - là một cấu trúc dữ liệu cho phép truy cập đọc (read) đồng thời từ nhiều thread, nhưng chỉ cho phép truy cập ghi (write) từ một thread tại một thời điểm.
    OnceLock<T> - là một cấu trúc dữ liệu cho phép thiết lập giá trị một lần duy nhất, sau đó chỉ có thể đọc.
    */
/* 
#![allow(unused_variables)]
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter: Arc<Mutex<i32>> = Arc::new(Mutex::new(0));
    let mut handles: Vec<thread::JoinHandle<()>> = vec![];

    for c in 0..5 {
        let cloned_counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            let mut num = cloned_counter.lock().unwrap();
            print!("{:?}: {} -> ", thread::current().id(), *num);
            *num += 1;
            thread::sleep(std::time::Duration::from_millis(500));
            println!("{}", *num);

        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("final counter: {}", *counter.lock().unwrap());
}
*/
/* 
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    let data = Arc::new(RwLock::new(vec![2024, 2025, 2026]));
    let mut handles: Vec<thread::JoinHandle<()>> = vec![];

    for _ in 0..2 {
        let write_data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let new = *write_data.read().unwrap().last().unwrap() + 1;
            let mut write_guard = write_data.write().unwrap(); // .write() sẽ block các thread khác đang đọc dữ liệu, và chỉ cho phép thread hiện tại ghi dữ liệu
            write_guard.push(new);
            thread::sleep(std::time::Duration::from_millis(500));
            println!("Write data: {:?}", *write_guard);
        });
        handles.push(handle);
    }

    for _ in 0..5 {
        let read_data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            // .read() cho phép nhiều thread đọc dữ liệu cùng lúc 
            let read_guard = read_data.read().unwrap();
            thread::sleep(std::time::Duration::from_millis(500));
            println!("Read data: {:?}", *read_guard);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

}
*/



use std::sync::OnceLock;
use std::thread;

struct BigData {
    data: Vec<i64>,
}

impl BigData {
    fn new() -> Self {
        // Simulate an expensive initialization
        println!("Initializing BigData...");
        println!("Thread ID: {:?}", thread::current().id());
        BigData {
            data: {
                thread::sleep(std::time::Duration::from_secs(2));
                vec![0; 1_000_000]
            }
        }
    }
}

fn get_global_bigdata() -> &'static BigData {
    static BIG_DATA: OnceLock<BigData> = OnceLock::new();
    BIG_DATA.get_or_init(|| BigData::new())
}

fn main () {
    let mut handles = vec![];

    for _ in 0..5 {
        let handle = thread::spawn(|| {
            let big_data = get_global_bigdata();
            println!("Thread ID: {:?}, BigData length: {}", thread::current().id(), big_data.data.len());
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}