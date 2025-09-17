use clap::Parser;
use composek::{
    cli::{Cli, Commands},
    commands::{GetCommand, MergeCommand, SetCommand, TemplateCommand, ValidateCommand}, STATUS_OK,
};
use std::process;

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Get {
            path,
            files,
            json,
            raw,
            yaml,
            merge,
        } => match GetCommand::execute(&files, &path, json, raw, yaml, merge) {
            Ok(output) => {
                println!("{output}");
                Ok(())
            }
            Err(e) => Err(e),
        },
        Commands::Set {
            file,
            path,
            value,
            no_backup,
        } => SetCommand::execute(&file, &path, &value, no_backup),
        Commands::Merge { files, output } => MergeCommand::execute(&files, output.as_ref()),
        Commands::Validate { files, strict } => match ValidateCommand::execute(&files, strict) {
            Ok(all_valid) => {
                if !all_valid {
                    process::exit(composek::STATUS_VALIDATION_ERROR);
                }
                Ok(())
            }
            Err(e) => Err(e),
        },
        Commands::Template { file, var, output } => {
            TemplateCommand::execute(&file, &var, output.as_ref())
        }
    };

    match result {
        Ok(_) => process::exit(STATUS_OK),
        Err(error) => {
            if cli.verbose {
                eprintln!("Debug: {error:?}");
            } else {
                eprintln!("Error: {error}");
            }
            process::exit(error.exit_code());
        }
    }
}
