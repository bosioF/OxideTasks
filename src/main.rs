use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

fn main() {
    println!("Welcome to OxideTasks, your CLI ToDo software.\n");
    let dir_path = Path::new("tasks");
    loop {
        let scelta = start();

        match scelta {
            1 => {
                if let Err(e) = new_task(dir_path) {
                    println!("Errore: {}", e);
                }
            }
            2 => println!("Edit Task (not implemented yet)"),
            3 => {
                if let Err(e) = show_tasks(dir_path) {
                    println!("Errore {}", e);
                }
            }
            _ => {
                println!("Goodbye");
                break;  
            }
        }

        //println!("\nPremi INVIO per tornare al menu...");
        //let mut pausa = String::new();
        //io::stdin().read_line(&mut pausa).unwrap();
    }
}

fn start() -> i32 {
    loop {
        let mut input = String::new();

        println!("1) New Task");
        println!("2) Edit Task");
        println!("3) Show Tasks");
        println!("4) Exit");
        println!("\nWhat would you like to do?");

        io::stdin().read_line(&mut input).expect("Input error.");
        match input.trim().parse::<i32>() {
            Ok(num) => return num,
            Err(_) => {
                println!("Input error.\n");
                continue;
            }
        };
    }
}

fn new_task(dir_path: &Path) -> io::Result<()> {
    if !dir_path.exists() {
        fs::create_dir_all(dir_path)?;
    }

    let task_name: String;
    let file_path: String;

    loop {
        let mut input = String::new();
        println!("Enter the title for this task: ");
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        let tmp_path = format!("tasks/{}.txt", input);
        if Path::new(&tmp_path).exists() {
            println!("Note with this title already exists, choose another name please.");
            continue;
        } else {
            task_name = input.to_string();
            file_path = tmp_path;
            break;
        }
    }

    let mut task_content = String::new();
    println!("Enter the content for this task: ");
    io::stdin().read_line(&mut task_content)?;

    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(&file_path)?;

    file.write_all(task_content.as_bytes())?;

    println!("Task '{}' saved successfully!\n", task_name);
    Ok(())
}

fn show_tasks(dir_path: &Path) -> io::Result<()> {
        let entries = fs::read_dir(dir_path)?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() {
                if let Some(name) = path.file_name() {
                    println!("{}", name.to_string_lossy().replace(".txt", ""));
                }
            }
        }

        Ok(())
}