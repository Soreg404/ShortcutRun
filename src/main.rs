use std::env::args;
use std::io;
use std::process::{exit, ExitCode, ExitStatus};
use windows::Win32::Foundation::*;
use windows::Win32::System::Console::*;

const HELPMSG: &str = "todo: write help msg";

fn main() -> ExitCode {
	match enable_ansi() {
		Ok(()) => {}
		Err(e) => {
			eprintln!("Failed to run shortcut (Failed to init VT)");
			eprintln!("Error: {e:?}");
			exit(1);
		}
	}


	let first_arg = args().nth(1);

	match &first_arg {
		None => {
			eprintln!("\x1b[93mMissing program to run!\x1b[0m");
			eprintln!("Type --help");
			return ExitCode::from(0xfe);
		}
		Some(s) => match s.as_str() {
			"--help" | "-h" | "/?" => {
				print!("{HELPMSG}");
				return ExitCode::from(0);
			}
			_ => {}
		}
	}

	let command_to_run = first_arg.unwrap();

	let mut cmd = std::process::Command::new(command_to_run);

	for arg in args().skip(2) {
		cmd.arg(arg);
	}

	match cmd.status() {
		Ok(status) => {
			ExitCode::from(status.code().unwrap() as u8)
		}
		Err(e) => {
			eprintln!("\x1b[91mFailed to run command!\x1b[0m");
			eprintln!("Error: {e:?}");
			ExitCode::from(0xff)
		}
	}
}

fn enable_ansi() -> io::Result<()> {
	unsafe {
		let handle: HANDLE = GetStdHandle(STD_OUTPUT_HANDLE)?;
		let mut mode = CONSOLE_MODE::default();

		if GetConsoleMode(handle, &mut mode).is_err() {
			return Err(io::Error::last_os_error());
		}

		if SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING).is_err() {
			return Err(io::Error::last_os_error());
		}
	}
	Ok(())
}
