fn get_input() -> Option<String> {
    Some("x".to_string())
}

fn parse(s: &str) -> Option<i32> {
    s.parse::<i32>().ok()
}

fn perfect_square(n: i32) -> Option<i32> {
    (0..=n).find(|x| x * x == n)
}

fn compute1() -> Option<i32> {
    let input = get_input()?;
    let number = parse(&input)?;
    perfect_square(number)
}

fn compute2() -> Option<i32> {
    get_input()
        .and_then(|input| parse(&input))
        .and_then(|number| perfect_square(number))
}

fn compute3() -> Result<i32, String> {
   let input = get_input().ok_or("No input!".to_string())?;
   let number = parse(&input).ok_or("Not a number!".to_string())?;
   perfect_square(number).ok_or("Not a perfect square!".to_string())
    
}

fn compute4() -> Result<i32, String> {
    let input = get_input().ok_or("No input!".to_string())?;
    let number = parse(&input).ok_or_else(|| {
        let mut msg = String::new();
        core::fmt::write(
            &mut msg,
            format_args!("`{}` is a invalid number", input)).unwrap();
        msg
    })?;
    
    perfect_square(number).ok_or("Not a perfect square!".to_string())
}

fn main() {
    println!("compute1:---------");
    if let Some(result) = compute1() {
        println!("Result: {}", result);
    } 

    println!("compute2:---------"); 
    match compute2() {
        Some(result) => println!("Result: {}", result),
        None => println!("Error!"),
    }

    println!("compute3:---------");
    match compute3() {
        Ok(r) => println!("Result: {}", r),
        Err(e) => println!("Error: {}", e)
    }

    println!("compute4:---------");
    match compute4() {
        Ok(r) => println!("Result: {}", r),
        Err(e) => println!("Error: {}", e)
    }
} 
