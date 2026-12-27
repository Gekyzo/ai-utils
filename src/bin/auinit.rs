use clap::Parser;
use std::{fs, io, path::PathBuf, process::ExitCode};

/// Create optional au scaffolding in a directory
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Directory to initialize (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let root = match args.path.canonicalize() {
        Ok(root) if root.is_dir() => root,
        Ok(_) => {
            eprintln!("auinit: path is not a directory: {}", args.path.display());
            return ExitCode::from(2);
        }
        Err(error) => {
            eprintln!("auinit: cannot access {}: {error}", args.path.display());
            return ExitCode::from(2);
        }
    };

    let destination = root.join(".au.toml");
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
    {
        Ok(_) => println!("Created {}", destination.display()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            match fs::symlink_metadata(&destination) {
                Ok(metadata) if metadata.is_file() => {
                    println!("Already exists: {}", destination.display());
                }
                _ => {
                    eprintln!(
                        "auinit: {} exists but is not a regular file",
                        destination.display()
                    );
                    return ExitCode::from(2);
                }
            }
        }
        Err(error) => {
            eprintln!("auinit: cannot create {}: {error}", destination.display());
            return ExitCode::from(3);
        }
    }

    // Prime the same plain-listing cache used by the first auls invocation.
    let _ = auls::cache::run(&root, 2000, false, true);

    println!(
        "Fill .au.toml with short descriptions of this directory's immediate children.\n\
         Add or update a [descriptions] table with each child name as a TOML key and its description as a string. Preserve other sections.\n\n\
         Prompt for an LLM:\n\
         Inspect the immediate children of {}. Update only the [descriptions] table in .au.toml and preserve other sections. \
         Use one entry per child, excluding .au.toml. \
         Describe each child's purpose based on evidence you can inspect; do not guess. \
         Keep every description to one line, at most 240 characters. \
         Quote TOML keys when needed. If you cannot inspect the directory, ask me for its listing.",
        root.display()
    );
    ExitCode::SUCCESS
}
