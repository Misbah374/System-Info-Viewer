# System Info Viewer

A Linux system information and resource monitoring tool built with **Rust**. It provides useful insights into system resources, disk information, and Linux block device I/O schedulers directly from the terminal.

## Features

- **System Information:** Displays OS name, kernel version, and hostname.
- **Memory Monitoring:** Shows total, used, and available RAM, along with RAM usage percentage.
- **Swap Information:** Displays total and used swap memory.
- **CPU Monitoring:** Shows the number of CPU cores and individual CPU usage.
- **Disk Information:** Displays disk names, mount points, filesystem types, total space, and available space.
- **I/O Scheduler Inspection:** Detects Linux block devices and displays their active and available I/O schedulers.

## Tech Stack

- **Language:** Rust
- **System Information:** `sysinfo` crate
- **Platform:** Linux

## Prerequisites

- A Linux-based operating system
- Rust and Cargo installed

## Installation & Setup

Clone the repository:

```bash
git clone https://github.com/Misbah374/System-Info-Viewer.git
```

Navigate to the project directory:

```bash
cd System-Info-Viewer
```

Build the project:

```bash
cargo build
```

Run the application:

```bash
cargo run
```

## Example Output

```text
===== General Information =====
OS Name: Ubuntu
Kernel: Linux kernel version
Hostname: system-host

===== Memory Information =====
Total RAM: ...
Used RAM: ...
Available RAM: ...
RAM Usage: ...

===== CPU Information =====
CPU Cores: ...

===== Disk Information =====
Device: ...
Mount Point: ...
Filesystem: ...

===== Disk Scheduler Information =====
Device: sda
Active Scheduler: mq-deadline
Available Schedulers: none, mq-deadline
```

*Note: Actual output depends on the host system and its hardware configuration.*

## Linux I/O Scheduler Inspection

The application reads scheduler information from:

```text
/sys/block/<device>/queue/scheduler
```

It identifies the active scheduler by detecting the scheduler enclosed in square brackets.

Some devices may not expose scheduler information. In such cases, the application reports that the information is unavailable.

## Limitations

- Designed for Linux systems.
- Some system information may vary depending on kernel version and hardware.
- Certain device information may be unavailable due to system configuration or permissions.

## Future Improvements

- Periodic resource monitoring
- Historical CPU and memory usage
- Improved terminal output formatting
- Additional system-level metrics

---

**Built with Rust 🦀**
