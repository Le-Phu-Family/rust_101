// use std::env;
// use std::fs;
// fn main() {
//     let args: Vec<String> = env::args().collect();
//     dbg!(args);
// }

// fn main() {
//     let args: Vec<String> = env::args().collect();

//     let query = &args[1];
//     let file_path = &args[2];

//     println!("Searching for {query}");
//     println!("In file {file_path}");

//     let contents = fs::read_to_string(file_path)
//         .expect("Should have been able to read the file");

//     println!("With text:\n{contents}"); 
// }

// fn main() {
//     let args: Vec<String> = env::args().collect();

//     let config = parse_config(&args);

//     println!("Searching for {}", config.query);
//     println!("In file {}", config.file_path);

//     let contents = fs::read_to_string(config.file_path)
//         .expect("Should have been able to read the file");

// }


// fn parse_config(args: &[String]) -> (&str, &str) {
//     (args[1].as_str(), args[2].as_str())
// }
// struct Config {
//     query: String,
//     file_path: String,
// }

// fn parse_config(args: &[String]) -> Config {
//     let query = args[1].clone();
//     let file_path = args[2].clone();

//     Config { query, file_path }
// }

// fn main() {
//     let args: Vec<String> = env::args().collect();

//     let config = Config::new(&args);

//     println!("Searching for {}", config.query);
//     println!("In file {}", config.file_path);
// }


// impl Config {
//     fn new(args: &[String]) -> Config {
//         if args.len() < 3 {
//             // panic!("not enough arguments");
//             return Err("not enough arguments");
//         }

//         let query = args[1].clone();
//         let file_path = args[2].clone();

//         Config { query, file_path }
//     }
// }

use std::{env, fs, process};
use std::error::Error;

use minigrep::search;

// Configuration
struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Self, &'static str> {
        if args.len() < 3 {
            return Err("Missing required arguments");
        }

        Ok(Self {
            query: args[1].clone(),
            file_path: args[2].clone(),
        })
    }
}

// Application execution
fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(&config.file_path)?;

    let matches = search(&config.query, &text);

    for line in matches {
        println!("{line}");
    }

    Ok(())
}

// Entry point
fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Configuration error: {err}");
        process::exit(1);
    });

    if let Err(err) = run(config) {
        eprintln!("Application error: {err}");
        process::exit(1);
    }
}