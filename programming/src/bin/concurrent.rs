use std::thread;
use std::time::Duration;

/* 
fn main() {
    thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            let id = thread::current().id();
            println!("from thread id: {:?}", id);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }

}
*/


// ==== Scope =====
// Câu hỏi là làm sao kiểm soát được pham vi hiệu lực của các biến khi làm việc với Threading? 

// static V1B: [i32; 3] = [2024, 2025, 2026]; // a global variables 
fn main() {
    let v1a: [i32; 3] = [2023, 2024, 2025];
    // let v1c: &'static [i32; 3] = &[2024, 2025, 2026]; // static cục bộ 

    // bây giờ muốn lấy giá trị bên ngoài thread và sửa chúng 
    // let v1d: &'static mut [i32; 3] = Box::leak(Box::new([2024, 2025, 2026])); 


    // let t1 = thread::spawn( || {
    //     for (i, e) in v1d.iter().enumerate() {
    //         println!("[{:?}]  v1a[{}]: {}",thread::current().id(), i, e);
    //     }
    // });

    // t1.join().unwrap();

    // let t2 = thread::spawn( || {
    //     v1d[2] = 2027;
    //     for (i, e) in v1d.iter().enumerate() {
    //         println!("[{:?}]  v1b[{}]: {}",thread::current().id(), i, e);
    //     }
    // });

    // t2.join().unwrap();

    // thread::scope()
    // là giới hạn 1 or nhiều thread trong 1 phạm vi, khi ra khỏi phạm vi thì các thread sẽ bị hủy 
    // mình có thể thay đổi giá trị bên ngoài 
    thread::scope(|s| {
        s.spawn(|| {
            for (i, e) in v1a.iter().enumerate() {
                println!("[{:?}]  v1a[{}]: {}",thread::current().id(), i, e);
            }
        });

        s.spawn(|| { 
            for (i, e) in v1a.iter().enumerate() {
                println!("[{:?}]  v1a[{}]: {}",thread::current().id(), i, e);
            }
        });
    });

    println!("v1 {:?}", v1a);
}
