use clap::Parser;

#[derive(Parser, Debug)]
pub struct Args {
    pub file: String,
}

pub fn parse() -> Args {
    Args::parse()
}
