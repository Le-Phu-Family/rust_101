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