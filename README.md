<div align="center">

<img src="banner.png" alt="AbyssSonar banner" width="70%">

# AbyssSonar

**A fast, lightweight network discovery toolkit for your terminal, written in Rust.**

[![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust&labelColor=101418)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/badge/release-0.4.0-96f1f1?labelColor=101418&logo=github&logoColor=white)](https://github.com/BinaryAbyss-Studios/AbyssSonar-rs/releases)
[![Platforms](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-8A2BE2)](https://github.com/BinaryAbyss-Studios/AbyssSonar-rs/releases)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](./LICENSE)
[![Discord](https://img.shields.io/badge/discord_server-96f1f1?labelColor=101418&logo=discord&logoColor=white)](https://discord.gg/A2HGSGVhey)
[![Last Commit](https://img.shields.io/github/last-commit/BinaryAbyss-Studios/AbyssSonar-rs?label=last%20commit&labelColor=101418&color=9ccbfb&logo=git&logoColor=white)](https://github.com/BinaryAbyss-Studios/AbyssSonar-rs/commits/main)
[![Repo Size](https://img.shields.io/github/repo-size/BinaryAbyss-Studios/AbyssSonar-rs?label=repo%20size&labelColor=101418&color=d3bfe6&logo=github&logoColor=white)](https://github.com/BinaryAbyss-Studios/AbyssSonar-rs)

</div>

---

## Overview

AbyssSonar bundles everyday reconnaissance and diagnostics tools into a single binary with a simple interactive menu. No juggling scripts, no heavy dependencies: pick a tool, enter a target, get results.

---
# Features
## Network Discovery 🔍
| Tool                     | What it does                                                                  |
| ------------------------ | ----------------------------------------------------------------------------- |
| **IP Lookup**            | Look up details about an IP address, such as location and network owner.      |
| **URL Lookup**           | Inspect a URL and gather information about the host behind it.                |
| **Discord ID Lookup**    | Resolve a Discord ID to its publicly available account information.           |
| **Whois Lookup**         | Fetch website information and data from publicly databases                    |
| **Subdomain Enumerator** | Discover subdomains for a target domain.                                      |
| **Sniffer**              | Capture and inspect network traffic on your machine.                          |
| **Port scanner**         | Scan the target ports and looks for vulnerabilities                           |
| **IP intelligence**      | all on one osint tool are used to identify ip/domains/url and dig through them|

## Network Utilities 🧰
| Tool                      | What it does                                                          |
| ------------------------- | --------------------------------------------------------------------- |
| **Password generator**    | Generate password wordlists and combinations of your desire.          |
| **HotSpot**               | Manage & create hotspots using network adapters.                      |
---

## Installation

### Prebuilt binaries

Download the latest binary for your platform from the [Releases](https://github.com/BinaryAbyss-Studios/AbyssSonar-rs/releases) page.

### Build from source

Requires [Rust](https://rustup.rs/) (stable toolchain) and Git.

```bash
git clone https://github.com/BinaryAbyss-Studios/AbyssSonar-rs.git
cd AbyssSonar-rs
cargo build --release
```

The compiled binary will be at `target/release/AbyssSonar-rs`.

### Install with Cargo

```bash
cargo install --path .
```

---

## Usage

Run the tool and choose an option from the menu:

```bash
./target/release/AbyssSonar
```

Enter the number of the tool you want, then follow the prompts.

> **Note:** The sniffer works at the network interface level, so it may require elevated privileges (for example `sudo` on Linux) depending on your system.
e
---

## Responsible Use

AbyssSonar is intended for learning, diagnostics, and **authorized** security testing. Only use it against systems, networks and accounts you own or have explicit permission to assess. You are responsible for following the laws and policies that apply to you.

---

## Contributing

Issues and pull requests are welcome. If you have an idea for a new tool or an improvement:

1. Fork the repository
2. Create a branch: `git switch -c feature/your-feature`
3. Commit your changes and push the branch
4. Open a pull request

Please run `cargo fmt` and `cargo clippy` before submitting.

---

## License

Released under the terms of the [LICENSE](LICENSE) file in this repository.

---

<div align="center">

Made with 🦀 by **BinaryAbyss Studios**

</div>
