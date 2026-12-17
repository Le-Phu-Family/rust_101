 /*
 Mối quan hệ giữa Send và Sync có thể mô tả như sau:
    T là Sync nếu và chỉ nếu &T là Send.
    T là Send nếu và chỉ nếu T có thể được di chuyển giữa các thread một cách an toàn.
Điều này có nghĩa là nếu một kiểu dữ liệu là Sync, 
thì các tham chiếu đến nó có thể được gửi giữa các thread mà không gặp vấn đề về an toàn bộ nhớ. 
Ngược lại, nếu một kiểu dữ liệu là Send, \
thì bản thân nó có thể được di chuyển giữa các thread mà không gặp vấn đề về an toàn bộ nhớ.
 
  */
 
 #![allow(dead_code)]
 #![allow(unused_variables)]
 #![warn(unused_imports)]
 use std::sync::{Arc, Mutex};
 use std::thread;

 fn main() {
    let mut s1 = String::from("Hello");

    let thread1 = thread::spawn(move || {
        s1.push_str(", world!");
        println!("{}", s1);
    });

    thread1.join().unwrap();
 }