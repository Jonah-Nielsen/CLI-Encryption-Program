mod args;
mod encrypt;
mod decrypt;
mod key_der;

use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    // Handle args and call the parser function
    let args: args::Args = args::parse_args();

    if args.encrypt 
    {
        encrypt::encrypt_file(&args)?;
    }
    else if args.decrypt
    {
        decrypt::decrypt_file(&args)?;
    }

    Ok(())
}
