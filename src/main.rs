use clap::Parser;
use serde::Serialize;

#[derive(Parser, Debug, Serialize)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    address: String,

    #[arg(short, long)]
    beneficiary_address: String,

    #[arg(short = 'm', long)]
    amount: i32,
}

fn main() {
    let args = Args::parse();

    let json = serde_json::to_string(&args).expect("Failed to serialize to JSON");
    println!("{}", json);
}