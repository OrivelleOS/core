use std::{path::PathBuf, process::{Command, ExitCode}};

use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "orivelleos", version, about = "OrivelleOS developer tools")]
struct Cli {
    #[command(subcommand)]
    command: CommandSet,
}

#[derive(Subcommand, Debug)]
enum CommandSet {
    /// Upload an Arch package to a target over SCP and optionally install it.
    Package(PackageCommand),
}

#[derive(Args, Debug)]
struct PackageCommand {
    #[command(subcommand)]
    action: PackageAction,
}

#[derive(Subcommand, Debug)]
enum PackageAction {
    /// Copy a .pkg.tar.* artifact to a target machine.
    Update {
        /// SSH destination, for example user@orivelle-test.
        #[arg(long)]
        target: String,
        /// Local package artifact to upload.
        #[arg(long)]
        artifact: PathBuf,
        /// Remote path where the artifact will be placed.
        #[arg(long, default_value = "/tmp/orivelle-package.pkg.tar.zst")]
        remote_path: String,
        /// Install the uploaded artifact with `sudo pacman -U`.
        #[arg(long)]
        install: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("orivelleos: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        CommandSet::Package(PackageCommand { action: PackageAction::Update {
            target, artifact, remote_path, install,
        }}) => update_package(&target, &artifact, &remote_path, install),
    }
}

fn update_package(target: &str, artifact: &PathBuf, remote_path: &str, install: bool) -> Result<(), String> {
    if !artifact.is_file() {
        return Err(format!("package artifact does not exist: {}", artifact.display()));
    }
    let name = artifact.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    if !name.contains(".pkg.tar.") {
        return Err("artifact must be an Arch package ending in .pkg.tar.*".into());
    }

    println!("Uploading {} to {target}:{remote_path}", artifact.display());
    let status = Command::new("scp")
        .arg("-p")
        .arg(artifact)
        .arg(format!("{target}:{remote_path}"))
        .status()
        .map_err(|error| format!("could not start scp: {error}"))?;
    if !status.success() {
        return Err(format!("scp exited with {status}"));
    }

    if install {
        println!("Installing the uploaded package on {target}");
        let status = Command::new("ssh")
            .arg(target)
            .arg("sudo")
            .arg("pacman")
            .arg("-U")
            .arg("--noconfirm")
            .arg(remote_path)
            .status()
            .map_err(|error| format!("could not start ssh: {error}"))?;
        if !status.success() {
            return Err(format!("remote pacman exited with {status}"));
        }
    }
    Ok(())
}

