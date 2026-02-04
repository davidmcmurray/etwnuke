use std::process::{Command, Stdio};

fn main() {
    let verbose: bool = std::env::args().nth(1).is_some_and(|arg| arg == "-v");
    let raw_logman_output: String = std::process::Command::new("logman")
        .arg("query")
        .arg("-ets")
        .output()
        .unwrap()
        .stdout
        .try_into()
        .unwrap();

    if verbose {
        println!("{}", &raw_logman_output);
    }

    for line in raw_logman_output.lines().filter(|l| l.contains("Trace ")) {
        let data_collector_set = line.split_once("Trace ").unwrap().0.trim();
        let mut command = Command::new("logman");
        command.arg("stop").arg(data_collector_set).arg("-ets");
        if verbose {
            eprintln!("-----------");
            dbg!(command).spawn().unwrap().wait().unwrap();
            eprintln!("-----------");
        } else {
            command
                .stderr(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
        }
    }
}
