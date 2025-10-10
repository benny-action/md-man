use regex::Regex;
use std::fs::File;
use std::io::{self, BufReader, Read, Write};

#[derive(Debug)]
pub struct MdParser {
    section_regex: Regex,
}

// TODO: replace the sentencer xml parsing fn, to work with md

impl MdParser {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let section_regex = Regex::new(r"[]")?; //FIXME: add regex for section ended by two spaces.

        Ok(MdParser { section_regex })
    }

    pub fn parse_file(&self, file_path: &str) -> Result<Vec<String>, Box<dyn , std::error::Error>> {
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
    }

    pub fn get_user_input(&self) -> Result<String, Box<dyn std::error::Error>> {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        Ok(input.trim().to_lowercase())
    }

    pub fn clear_screen(&self) {
        print!("\x1B[2J\x1B[1;1H");
        io::stdout().flush().unwrap();
    }

    //TODO: funtions to add
    // - Document Flags: Save and Edit
    // - Wrap text
    // - Display Flags
    // - Show instructions
    // - "Interactive" Mode...
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <md_file>", args[0]);
        eprintln!("Example: {} document.md", args[0]);
        std::process::exit(1);
    }

    let file_path = args[1];
    let parser = //FIXME: md parser to go here

    println!("Parsing MD file: {}", file_path);
    println!("Please wait... \n")
}
