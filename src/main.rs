use std::io::{self, Write};
use std::process::Command;

fn main() -> io::Result<()> {
    loop {
        print!("{}@{}$ ", whoami::username()?, whoami::hostname()?);
        io::stdout().flush()?;

        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }

        let line = line.trim().to_lowercase();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts[0] {
            "exit" => break,

            "cd" => {
                let dir = parts.get(1).copied().unwrap_or("/");
                if let Err(err) = std::env::set_current_dir(dir) {
                    eprintln!("cd: {err}");
                }
            }

            command => match Command::new(command).args(&parts[1..]).status() {
                Ok(_) => {}
                Err(_) => eprintln!("{command}: no such command..."),
            },
        }
    }

    Ok(())
}
