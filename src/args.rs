use clap::Parser;

#[derive(Parser)]
pub struct Args 
{
  #[arg(short)]
  pub encrypt: bool,     // -- -e means encrypt
  
  #[arg(short)]  
  pub decrypt: bool,     // -- -d means decrypt
  
  #[arg(short)]  
  pub input: String,     // -i pathToYourFile for your input file
  
  #[arg(short)]  
  pub output: String,    // -o pathToYourFile for your output file

  #[arg(short)]
  pub password: String,  // -p password for your password
}


pub fn parse_args() -> Args
{
  Args::parse()
}
