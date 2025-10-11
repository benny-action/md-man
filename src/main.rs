use std::error::Error;
use std::fs::{self};
use std::io::{self, Write};

#[derive(Debug)]
pub struct MdParser {
    markdown: String,
}

impl MdParser {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let markdown: String = fs::read_to_string("doc.md").expect("failed to read file"); //FIXME: arg path

        Ok(MdParser { markdown })
    }

    pub fn convert_to_vec(&self) -> Vec<&str> {
        let markdown = "dsjk";

        let sections: Vec<&str> = markdown
            .split("\n\n")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        return sections;
    }

    pub fn get_user_input(&self) -> Result<String, Box<dyn Error>> {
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

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <md_file>", args[0]);
        eprintln!("Example: {} document.md", args[0]);
        std::process::exit(1);
    }

    println!("Parsing MD file: "); //file path); 
    println!("Please wait... \n");

    Ok(())
}
