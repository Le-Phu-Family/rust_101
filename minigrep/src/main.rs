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

use minigrep::{search, search_case_insensitive};

// Configuration
struct Config {
    query: String,
    file_path: String,
    ignore_case: bool,
}

// Configuration initialization
impl Config {
    fn build(
        mut args: impl Iterator<Item = String>,
    ) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}
/*
impl Config {
    fn build(args: &[String]) -> Result<Self, &'static str> {
        if args.len() < 3 {
            return Err("Usage: minigrep <query> <file_path>");
        }

        Ok(Self {
            query: args[1].clone(),
            file_path: args[2].clone(),
            ignore_case: env::var("IGNORE_CASE").is_ok(),
        })
    }
}
*/

// Application workflow
fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(&config.file_path)?;

    let matches = if config.ignore_case {
        search_case_insensitive(&config.query, &text)
    } else {
        search(&config.query, &text)
    };

    for line in matches {
        println!("{line}");
    }

    Ok(())
}

// Entry point
fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(err) = run(config) {
        eprintln!("Application failed: {err}");
        process::exit(1);
    }
}