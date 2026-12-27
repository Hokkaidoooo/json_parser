use json_parser::Json;
use std::io;
use std::str::FromStr;

fn main() -> io::Result<()> {
    let src = io::read_to_string(io::stdin())?;
    match Json::from_str(&src) {
        Ok(json) => println!("{json}"),
        Err(errors) => {
            for error in errors {
                println!("{error}");
            }
        }
    }
    Ok(())
}
