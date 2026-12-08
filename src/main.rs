#![forbid(unsafe_code)]
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("usage: {} <spec.json|yaml> [endpoints|lint|info]", args[0]);
        return;
    }
    let text = match fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    let spec = match api_documentation::parse_spec(&text) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("parse error: {e}");
            std::process::exit(1);
        }
    };
    match args.get(2).map(|s| s.as_str()).unwrap_or("endpoints") {
        "info" => {
            println!(
                "version={:?} title={:?} servers={:?} ops={} schemas={} security={:?}",
                spec.version,
                spec.title,
                spec.servers,
                spec.operations.len(),
                spec.component_schemas,
                spec.security_schemes
            );
        }
        "lint" => {
            let l = api_documentation::lint(&spec);
            if l.is_empty() {
                println!("OK");
            } else {
                for x in l {
                    println!("warn: {x}");
                }
            }
        }
        _ => print!("{}", api_documentation::render_table(&spec)),
    }
}
