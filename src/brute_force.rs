use std::process::{Command, exit};
use std::thread::{JoinHandle,available_parallelism,spawn};
use std::time::Instant;

pub const MAX_PASSWORD_LENGTH: usize = 8;
const FIRST_CHAR: u8 = b'!';
const LAST_CHAR: u8 = b'~';

pub fn get_password_for_archive (
    archive_filename: String,
    max_password_length: usize
) {
    let start_time = Instant::now();
    check_1_char_passwords(&archive_filename, start_time);
    check_multi_char_passwords(&archive_filename, max_password_length, start_time);
}

fn check_1_char_passwords(filename: &str, timer: Instant) {
    println!("Checking passwords with length of 1 character...");
    for i in FIRST_CHAR..=LAST_CHAR {
        let password = char::from(i).to_string();
        if test_password(filename, password.as_str()) {
            println!(
                "Password found: {} ({:.3} secs)",
                password,
                timer.elapsed().as_secs_f64()
            );
        }
    }
    println!("done in {:.3} secs!", timer.elapsed().as_secs_f64());
}

fn check_multi_char_passwords(
    filename: &str,
    max_password_length: usize,
    timer: Instant
) {

    let max_threads = available_parallelism().unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        exit(1);
    }).get();

    for i in 2..=max_password_length {

        println!("Checking passwords with length of {} characters...", i);

        let mut next_char = FIRST_CHAR;

        'first_char_loop: loop {

            let mut handles: Vec<JoinHandle<()>> = Vec::with_capacity(max_threads);

            for _ in 0..max_threads {

                let f_name = filename.to_string();
                let new_thread = spawn(move || {
                    create_password_threaded(
                        f_name.as_str(),
                        next_char,
                        i,
                        timer
                    );
                });
                handles.push(new_thread);

                next_char += 1;
                if next_char > LAST_CHAR {
                    break;
                }
            }

            for handle in handles {
                handle.join().unwrap();
            }

            if next_char > LAST_CHAR {
                break 'first_char_loop;
            }

        }

        println!("done in {:.3} secs!", timer.elapsed().as_secs_f64());

    }

}

fn create_password_threaded(
    filename: &str,
    first_char: u8,
    password_len: usize,
    timer: Instant
) {

    let mut pw_vec: Vec<u8> = vec![0; password_len];
    pw_vec[0] = first_char;

    if create_passwords(filename, &mut pw_vec, password_len, 1) {
        let password = String::from_utf8(pw_vec.clone()).unwrap();
        println!(
            "Password found: {} ({:.3} secs)!",
            password,
            timer.elapsed().as_secs_f64()
        );
        exit(0);
    }

}

fn create_passwords(
    filename: &str,
    pw_vec: &mut Vec<u8>,
    pw_length: usize,
    pw_vec_index: usize,
) -> bool {

    for i in b'!'..=b'~' {

        pw_vec[pw_vec_index] = i;

        if pw_vec_index < pw_length - 1{

            if create_passwords(filename, pw_vec, pw_length, pw_vec_index + 1) {
                return true;
            }

        } else {

            let password = String::from_utf8(pw_vec.clone()).unwrap_or_else(|e| {
                eprintln!("Error: {} ({:?})", e, pw_vec);
                exit(3);
            });

            if test_password(filename, &password) {
                return true;
            }

        }

    }

    false
}

fn test_password(filename: &str, password: &str) -> bool {

    let program = "/usr/bin/7z";
    let pw_arg = format!("-p{}", password);

    let output = Command::new(program)
        .arg("x")
        .arg("-y")
        .arg(pw_arg.as_str())
        .arg(filename)
        .output()
        .unwrap_or_else(|e| {
            eprintln!("Error: {}", e);
            exit(4);
        });

    let exitcode = output.status.code().unwrap_or(255);

    if exitcode == 0 {
        dbg!(password);
        return true;
    }

    false
}
