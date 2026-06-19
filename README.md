# App Locker (Minecraft Blocker)

A lightweight, background-running Windows executable built with Rust. This application continuously monitors system processes and automatically terminates specific applications (e.g., Minecraft) to prevent unauthorized access.

Developed on **macOS** and cross-compiled to a native **Windows `.exe`** without needing a Windows development environment.

## System Architecture & How It Works

* **Process Monitoring:** Utilizes the `sysinfo` crate to scan all active processes on the operating system in real-time.
* **Target Detection:** Scans process names for specific keywords (e.g., `minecraft`, `javaw`).
* **Instant Termination:** Once a target process is detected, it sends a kill signal to terminate it immediately.
* **Low Resource Consumption:** Runs in a continuous loop with a 2-second delay (`thread::sleep`) to ensure minimal CPU and Memory footprint.
* **No Dependency Required:** Compiled as a standalone `.exe`, meaning the target Windows machine does not need Rust or any other runtime installed.

---

## Project Structure

* **`src/main.rs`**: The core application logic (Process monitoring loop and kill execution).
* **`Cargo.toml`**: Manages project metadata and dependencies (e.g., `sysinfo = "0.29"`).
* **`.cargo/config.toml`**: Essential configuration file for **Cross-Compilation**. It directs the Rust compiler to use `mingw-w64` to build the Windows executable on a macOS host.

---

## Prerequisites (For macOS Development)

To build and compile this project on a Mac, you need the following tools installed:

1.  **Homebrew** (macOS package manager)
2.  **Rust & Cargo** (via `rustup`)
3.  **MinGW-w64** (C++ Compiler for Windows)

---

## Installation & Setup Environment

**1. Install Rust (if not already installed):**
```bash
curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh
source "$HOME/.cargo/env"
```

**2. Install Windows Build Tools for macOS:**

```bash
brew install mingw-w64
```

**3. Add Windows Target to Rustup:**

```bash
rustup target add x86_64-pc-windows-gnu
```

**4. Setup Linker Configuration:**
Ensure you have the `.cargo/config.toml` file at the root of your project with the following content:

```toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
```

---

## Available Commands

Here are the primary commands for development and building:

### Local Testing (macOS)

Compile and run the application locally on your Mac to test the logic before building for Windows.

```bash
cargo run
```

### Build for Production (Windows `.exe`)

Cross-compile the Rust code into a highly optimized, standalone Windows executable file.

```bash
cargo build --target x86_64-pc-windows-gnu --release
```

---

## Deployment & Usage

1. Run the production build command mentioned above.
2. Navigate to the release directory: `target/x86_64-pc-windows-gnu/release/`
3. Copy the **`app_locker.exe`** file to your target Windows machine (via USB or Cloud Drive).
4. Double-click the `.exe` file on Windows. It will run in the background and terminate the game whenever it is launched.

---

## References & Documentation

* [Rust Official Documentation](https://doc.rust-lang.org/book/)
* [sysinfo Crate Docs](https://docs.rs/sysinfo/latest/sysinfo/)
