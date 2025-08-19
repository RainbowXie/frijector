use clap::{ArgGroup, CommandFactory, Parser};
use frida::{DeviceType, Frida, Inject, SpawnOptions};
use std::{fs, sync::LazyLock};

static FRIDA: LazyLock<Frida> = LazyLock::new(|| unsafe { Frida::obtain() });
#[derive(Parser, Debug)]
#[command(group(
    ArgGroup::new("conn")
        .required(true)
        .args(["usb", "host"])
))]
#[command(group(
    ArgGroup::new("target")
        .required(true)
        .args(["attach_pid", "file", "attach_name"])
))]
struct Args {
    /// connect to USB device
    // #[clap(short = 'U', long = "usb")]
    #[arg(short = 'U', long = "usb", action = clap::ArgAction::SetTrue)]
    usb: bool,

    /// connect to remote frida-server on HOST
    #[clap(short = 'H', long = "host")]
    host: Option<String>,

    /// load CMODULE
    #[clap(short = 'C', long = "cmodule")]
    cmodule: String,

    /// attach to PID
    #[clap(short = 'p', long = "attach_pid")]
    attach_pid: Option<u32>,

    /// spawn FILE
    #[clap(short = 'f', long = "file")]
    file: Option<String>,

    /// attach to NAME
    #[clap(short = 'n', long = "attach_name")]
    attach_name: Option<String>,

    /// a function name that will be called after injection
    #[clap(short = 'e', long = "entrypoint")]
    entrypoint: String,

    /// argument the entrypoint function will use
    #[clap(short = 'a', long = "arg")]
    arg: String,
}

enum Connection {
    USB,
    Host(String),
}

enum Target {
    AttachPid(u32),
    AttachName(String),
    File(String),
}

impl Args {
    fn connection(&self) -> Connection {
        if self.usb {
            Connection::USB
        } else {
            Connection::Host(self.host.clone().unwrap())
        }
    }

    fn target(&self) -> Target {
        if let Some(pid) = self.attach_pid {
            Target::AttachPid(pid)
        } else if let Some(name) = self.attach_name.clone() {
            Target::AttachName(name)
        } else if let Some(file) = self.file.clone() {
            Target::File(file)
        } else {
            panic!("No target specified");
        }
    }
}

fn show_help_and_exit() -> ! {
    let mut cmd = Args::command();
    let _ = cmd.print_long_help();
    eprintln!();
    std::process::exit(-1)
}

fn parse_args_or_show_help() -> Args {
    match Args::try_parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            show_help_and_exit();
        }
    }
}

fn main() {
    let args = parse_args_or_show_help();

    let device_manager = frida::DeviceManager::obtain(&FRIDA);
    let mut device: frida::Device;

    match &args.connection() {
        Connection::Host(host) => {
            device = device_manager.get_remote_device(&host).unwrap();
        }
        Connection::USB => {
            device = device_manager.get_device_by_type(DeviceType::USB).unwrap();
        }
    }

    println!("[*] Frida version: {}", frida::Frida::version());
    println!("[*] Device name: {}", device.get_name());

    let entrypoint: &str = args.entrypoint.as_str();
    let arg: &str = args.arg.as_str();

    let pid: u32 = match &args.target() {
        Target::AttachName(name) => device
            .enumerate_processes()
            .iter()
            .find(|p| p.get_name() == name)
            .unwrap_or_else(|| {
                eprintln!(
                    "[-] Failed to spawn: unable to find process with name '{}'",
                    name
                );
                std::process::exit(0)
            })
            .get_pid(),
        Target::File(file) => device
            .spawn(file, &SpawnOptions::new())
            .unwrap_or_else(|e| {
                eprintln!("[-] Failed to spawn process: {}", e);
                std::process::exit(0)
            }),
        Target::AttachPid(pid) => pid.clone(),
    };

    let module_path = args.cmodule.as_str();
    let bytes = fs::read(module_path).unwrap_or_else(|e| {
        eprintln!("[-] Failed to read {}: {}", module_path, e);
        std::process::exit(0)
    });

    let id = device
        .inject_library_blob_sync(pid, &bytes, entrypoint, arg)
        .unwrap_or_else(|e| {
            eprintln!("[-] {}", e);
            std::process::exit(0)
        });

    println!("[*] Injected, id={}", id);
}
