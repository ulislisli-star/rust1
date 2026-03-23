use std::env;
use std::fs::{OpenOptions, read_to_string};
use std::io::Write;

use chrono::Local;

const LOG_FILE: &str = "log.txt";

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("사용법: log add \"내용\" | log list");
        return;
    }

    match args[1].as_str() {
        "add" => {
            if args.len() < 3 {
                println!("내용을 입력하세요");
                return;
            }
            add_log(&args[2]);
        }
        "list" => {
            list_logs();
        }
        _ => {
            println!("알 수 없는 명령어");
        }
    }
}

fn add_log(message: &str) {
    let now = Local::now().format("%Y-%m-%d %H:%M");

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE)
        .unwrap();

    writeln!(file, "{} {}", now, message).unwrap();

    println!("저장됨!");
}

fn list_logs() {
    match read_to_string(LOG_FILE) {
        Ok(content) => println!("{}", content),
        Err(_) => println!("로그 없음"),
    }
}