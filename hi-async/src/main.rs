use tokio::time::{sleep, Duration};

async fn get_data() -> i32 {
    sleep(Duration::from_secs(2)).await;
    100
}

#[tokio::main]
async fn main() {
    let result = get_data().await;

    println!("Result: {result}");
}