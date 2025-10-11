use clap::{Parser, Subcommand};
use rpassword::prompt_password;
use std::{
    env,
    fs::{File, create_dir_all},
    io::Write,
};

// TODO: config should be in config dir in toml

// TODO: commands
// sg_sync login saldo # input, encrypt, and store API token; if token exists, report that and exit
// sg_sync login saldo -f (--force) # override existing token
// sg_sync login google # similar to saldo
// sg_sync login google -f (--force) # similar to saldo
// sg_sync range # only column range is allowed
// sg_sync range RANGE_EXPR # must not be the same column as cat_col
// sg_sync cal_col
// sg_sync cat_col COLUMN_NAME # must not be the same column as range
// sg_sync sync

#[derive(Debug, Parser)]
#[command(about = "Saldo app -> GSheet sync", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Input and store the Saldo app JWT API token
    Login,
}

const GENERIC_CONFIG_DIR: &str = ".config";
const CONFIG_DIR: &str = "sg_sync";

fn main() {
    let args = Cli::parse();

    let cmd_result = match args.command {
        Command::Login => login(),
    };

    match cmd_result {
        Ok(ok_msg) => println!("🟢 {}", ok_msg),
        Err(err) => eprintln!("❌ {}", err),
    }
}

fn login() -> Result<&'static str, String> {
    let home_dir = env::home_dir().ok_or("Unable to find user home dir")?;
    let config_dir = home_dir.join(GENERIC_CONFIG_DIR);
    let config_dir = config_dir.join(CONFIG_DIR);

    create_dir_all(&config_dir)
        .map_err(|err| format!("Failed to create config directory: {}", err))?;

    let api_token = prompt_password("Enter a Saldo app API token:\n")
        .map_err(|err| format!("Failed to read the token: {}", err))?;

    let token_file = config_dir.join("token");
    let mut file = File::create(&token_file)
        .map_err(|err| format!("Failed to create config file: {}", err))?;
    file.write_all(api_token.as_bytes())
        .map_err(|err| format!("Failed to write to config file: {}", err))?;

    Ok("Login successful")
}
