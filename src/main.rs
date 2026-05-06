use minigrep::{search, search_case_insensitive, search_case_insensitive_v2, search_v2};
use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{BufRead, BufReader},
    process,
};

fn main() {
    // let args: Vec<String> = env::args().collect();
    // dbg!(args);

    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arugments: {err}");
        process::exit(12);
    });

    println!("In file path: {}", config.file_path);

    if let Err(e) = run_v2(config) {
        eprintln!("Application error: {e}");
        process::exit(3);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results: Box<dyn Iterator<Item = &str> + '_> = if config.ignore_case {
        Box::new(search_case_insensitive(&config.query, &contents))
    } else {
        Box::new(search(&config.query, &contents))
    };

    // println!("With text: \n{contents}");
    for line in results {
        println!("{line}");
    }

    Ok(())
}

fn run_v2(config: Config) -> Result<(), Box<dyn Error>> {
    let file = File::open(config.file_path)?;
    let reader = BufReader::new(file);
    let lines = reader.lines();

    let results: Box<dyn Iterator<Item = String> + '_> = if config.ignore_case {
        Box::new(search_case_insensitive_v2(&config.query, lines))
    } else {
        Box::new(search_v2(&config.query, lines))
    };

    for line in results {
        println!("{line}");
    }
    Ok(())
}

struct Config {
    query: String,
    file_path: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();
        let query = match args.next() {
            Some(query) => query,
            None => return Err("no query parameter present"),
        };
        let file_path = match args.next() {
            Some(path) => path,
            None => return Err("no file path parameter present."),
        };

        let ignore_case = env::var("MG_IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}
