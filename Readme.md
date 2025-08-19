# frijector

A command-line tool powered by the [Frida](https://frida.re/) framework to inject a C module into a target process.

## Features

- Connect to a local or remote `frida-server`.
- Target a process by its PID or name.
- Spawn a new process from an executable file.
- Inject a C module (`.so` or `.dll`) into the target process.
- Call a specific entrypoint function within the injected module.
- Pass a string argument to the entrypoint function.

## Prerequisites

- Rust and Cargo installed.
- A running `frida-server` on the target machine (for remote or mobile injection).

## Building

1.  Clone the repository:
    ```sh
    git clone <your-repo-url>
    cd frijector
    ```

2.  Build the project:
    ```sh
    cargo build --release
    ```
    The executable will be located at `target/release/frijector`.

## Usage

The tool requires specifying a connection method (USB or host) and a target (PID, name, or file).

### Connection Options

-   `-U`, `--usb`: Connect to a USB device.
-   `-H`, `--host <HOST>`: Connect to a remote frida-server at the specified host and port (e.g., `127.0.0.1:27042`).

### Target Options

-   `-p`, `--attach-pid <PID>`: Attach to a running process by its Process ID.
-   `-n`, `--attach-name <NAME>`: Attach to a running process by its name.
-   `-f`, `--file <FILE>`: Spawn a new process from the specified executable file.

### Injection Options

-   `-C`, `--cmodule <CMODULE>`: **(Required)** Path to the C module file to be injected.
-   `-e`, `--entrypoint <ENTRYPOINT>`: **(Required)** The name of the function to be called after injection.
-   `-a`, `--arg <ARG>`: **(Required)** The string argument to be passed to the entrypoint function.

### Examples

**1. Inject into a process by name on a local USB device:**

```sh
./frijector --usb --attach-name "target-process" --cmodule "/path/to/module.so" --entrypoint "main" --arg "some_argument"
```

**2. Spawn an executable and inject into it (connecting to a remote host):**

```sh
./frijector --host "192.168.1.100:27042" --file "/bin/ls" --cmodule "/path/to/module.so" --entrypoint "main" --arg "some_argument"
```

**3. Attach to a process by PID:**

```sh
./frijector --usb --attach-pid 1234 --cmodule "/path/to/module.so" --entrypoint "main" --arg "some_argument"
```

## License

This project is developed under the terms of the MIT license.
