# App Locker Tool

A scalable, interactive, and lightweight application locker and process monitor. Built in Rust, this tool allows users to restrict access to specific applications, set time limits, and manage passwords via a Command-Line Interface (CLI), while a background thread continuously enforces the rules.

Developed on **macOS** and cross-compiled to a native **Windows `.exe`** without requiring a Windows development environment.

## System Architecture & How It Works

* **Concurrency (Multithreading):** Operates on a dual-thread architecture. The Main Thread handles the interactive CLI UI, while an isolated Background Thread continuously monitors the OS processes.
* **Persistent Storage:** Uses `serde` and `serde_json` to save configurations (locked apps, passwords, and time limits) to a local `database.json` file, ensuring state persists across reboots.
* **Dynamic Target Detection:** Scans process names dynamically based on user input. No hardcoded targets.
* **Instant Termination:** Once a restricted process is detected and the time limit has expired (or it's explicitly locked), a kill signal is sent to terminate it immediately.
* **Low Resource Consumption:** The background service runs in a continuous loop with a 2-second delay (`thread::sleep`) to ensure a minimal CPU and Memory footprint.
* **No Dependency Required:** Compiled as a standalone native `.exe`. The target Windows machine does not need Rust or any other runtime installed.

---

## Project Structure

* **`src/main.rs`**: Contains the core logic, including the CLI parser, State Management (`Arc<Mutex<T>>`), and the Process monitoring loop.
* **`database.json`**: Auto-generated persistent storage file for application configurations and passwords.
* **`Cargo.toml`**: Manages project metadata and dependencies (e.g., `sysinfo = "0.39"`, `serde`, `serde_json`).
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

## Usage & CLI Commands

Once the application is running, it opens an interactive CLI. Type `help` to see all available commands:

* `lock(app_name)` - Add and lock a specific application process.
* `remove(app_name)` - Remove an application from the monitoring list.
* `list()` - Display all locked applications.
* `detail(app_name)` - Show the configuration (password, time limit, state) of a specific app.
* `setPassword(app_name)` - Securely set or change the password for an application.
* `setTime(app_name)` - Set an active time limit (in minutes) for the application.
* `open(app_name)` - Unlock the application with the correct password to use it for the allotted time.
* `exit` - Safely close the App Locker Tool.

---

## Available Commands (Development)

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

## Deployment

1. Run the production build command mentioned above.
2. Navigate to the release directory: `target/x86_64-pc-windows-gnu/release/`
3. Copy the **`app_locker.exe`** file to your target Windows machine (via USB or Cloud Drive).
4. Run the `.exe` file on Windows.

---

## References & Documentation

* [Rust Official Documentation](https://doc.rust-lang.org/book/)
* [sysinfo Crate Docs](https://docs.rs/sysinfo/latest/sysinfo/)
* [Serde Framework](https://serde.rs/)