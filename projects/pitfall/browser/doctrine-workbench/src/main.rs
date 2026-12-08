use std::io::{self, Read, Write};
fn main() {
    let mut request = String::new();
    let response = match io::stdin()
        .take(pitfall_doctrine_workbench::MAX_REQUEST_BYTES as u64 + 1)
        .read_to_string(&mut request)
    {
        Ok(_) => pitfall_doctrine_workbench::check(&request),
        Err(_) => pitfall_doctrine_workbench::refusal("Stdin", "Expected UTF-8 request on stdin"),
    };
    if writeln!(io::stdout().lock(), "{response}").is_err() {
        std::process::exit(2);
    }
    let code = match serde_json::from_str::<serde_json::Value>(&response) {
        Ok(value) => match value["kind"].as_str() {
            Some("refusal") => 2,
            Some("report") => match value["native_exit"].as_u64() {
                Some(0) => 0,
                Some(1) => 1,
                _ => 3,
            },
            _ => 3,
        },
        Err(_) => 3,
    };
    std::process::exit(code);
}
