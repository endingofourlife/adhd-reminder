use notify_rust::{Notification};
use std::{process, thread, time::Duration};
use std::env;

#[derive(Debug)]
enum ArgsError {
    MissingValue(String),
    InvalidValue(String),
}

struct Args {
    time_minutes: u64,
    age: Option<u8>,
}
impl Default for Args {
    fn default() -> Self {
        Self {
            time_minutes: 30,
            age: None,
        }
    }
}

fn parse_args(args: &[String]) -> Result<Args, ArgsError> {
    let mut result = Args::default();
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--age" => {
                i += 1;
                if i >= args.len() {
                    return Err(ArgsError::MissingValue("--age".to_string()))
                }
                result.age = Some(args[i].parse().map_err(|_|
                    ArgsError::InvalidValue(format!("age: {}", args[i])))?);
            },
            "--time" => {
                i += 1;
                if i >= args.len() {
                    return Err(ArgsError::MissingValue("--time".to_string()))
                }
                result.time_minutes = args[i].parse().map_err(|_|
                    ArgsError::InvalidValue(format!("time: {}", args[i])))?
            },
            _ => return Err(ArgsError::InvalidValue(args[i].clone())),
        }
        i += 1;
    }

    Ok(result)
}

fn start(args: Args) -> ! {
    let interval_seconds = args.time_minutes * 60;

    let (summary, body) = match args.age {
        Some(age) => ("Reminder", format!("≈{} years left. Stop wasting time. Act now.", (78u8.saturating_sub(age) as u64) * 525_600)),
        None => ("Reminder", "Time is running out. Start doing what matters.".to_string()),
    };

    loop {
        if let Err(e) = Notification::new().summary(summary).body(&body).show() {
            eprint!("Failed to show notification: {}", e);
            thread::sleep(Duration::from_secs(60));
            continue;
        }
        thread::sleep(Duration::from_secs(interval_seconds));
    }
}

fn main(){
    let args: Vec<String> = env::args().skip(1).collect();

    match parse_args(&args) {
        Ok(args) => {
            println!("Starting with: time={}, age={:?}", args.time_minutes, args.age);
            start(args);
        },
        Err(ArgsError::MissingValue(flag)) => {
            eprintln!("Missing value for flag: {}", flag);
            process::exit(1);
        },
        Err(ArgsError::InvalidValue(value)) => {
            eprintln!("Invalid value: {}", value);
            process::exit(1);
        }
    }
}