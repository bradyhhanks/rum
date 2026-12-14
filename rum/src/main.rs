use rum::loader::load_file;
use rum::machine::Machine;
use std::io;

fn run() -> Result<(), String> {
    let mut args = std::env::args_os();
    args.next();
    let filename = args.next().ok_or_else(|| "Usage: rum <program.um>".to_string())?;
    if args.next().is_some() {
        return Err("Usage: rum <program.um>".to_string());
    }

    let program = load_file(filename)?;
    let mut machine = Machine::new(program)?;
    machine.run(&mut io::stdin(), &mut io::stdout())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
