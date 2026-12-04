[English](README.md) | [한국어](README.ko.md)

<h1 align="center">dure-installer</h1>

<p align="center">
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="License: MIT"></a>
  <a href="LICENSE-Apache-2.0"><img src="https://img.shields.io/badge/License-Apache_2.0-blue?style=for-the-badge" alt="License: Apache 2.0"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-nightly-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust nightly"></a>
  <img src="https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black" alt="Linux">
  <img src="https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white" alt="macOS">
  <img src="https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Windows">
  <img src="https://img.shields.io/badge/Android-3DDC84?style=for-the-badge&logo=android&logoColor=white" alt="Android">
</p>

**Deploy and manage Mycart e-commerce backend and Prosody XMPP server on GCP — DNS, SSH, security, and store operations from one tool.**

<table>
<tr><td><b>Server deployment</b></td><td>Provision GCP Compute Engine VMs, configure firewall rules, manage IPs and billing — no cloud console required.</td></tr>
<tr><td><b>Application install</b></td><td>Install Mycart (REST API + admin panel) and Prosody XMPP, configure nginx, fail2ban-rs, and nftables automatically.</td></tr>
<tr><td><b>DNS management</b></td><td>Register domains and manage records (A, CNAME, SRV, TXT) via Cloudflare, GCP Cloud DNS, DuckDNS, or Porkbun. CDN and bare-host modes.</td></tr>
<tr><td><b>Security hardening</b></td><td>GCE firewall rules, nftables config, fail2ban-rs intrusion prevention, SSH key management with encrypted keyring (KeePass format).</td></tr>
<tr><td><b>Store operations</b></td><td>View store stats, manage crontab jobs, fetch service logs (Mycart, XMPP proxy, fail2ban-rs), and monitor services remotely over SSH.</td></tr>
<tr><td><b>GUI + CLI</b></td><td>Full egui Material3 desktop app on Linux/macOS/Windows, native Android app, and a headless CLI for scripting and servers.</td></tr>
</table>

---

## Quick Start

### Prerequisites

- Rust nightly: `rustup default nightly`

### Install from release

```bash
# Linux x86_64
wget https://github.com/dure-one/dure-installer/releases/latest/download/dure-linux-x86_64
chmod +x dure-linux-x86_64
sudo mv dure-linux-x86_64 /usr/local/bin/dure-installer
```

### Build from source

```bash
git clone https://github.com/dure-one/dure-installer.git
cd dure-installer
cargo build --release
```

### First run

```bash
# GUI mode
dure-installer

# CLI mode
dure-installer profile create mystore mypassword
dure-installer profile login  mystore mypassword
dure-installer platform list
```

---

## CLI Usage

### Profile

```bash
dure-installer profile create <name> <password>
dure-installer profile login  <name> <password>
dure-installer profile logout
dure-installer profile list
dure-installer profile delete <name>
```

### Platform (GCP)

```bash
dure-installer platform list
dure-installer platform add    <name> --gcp_project_id <project-id>
dure-installer platform del    <name>

# VM lifecycle
dure-installer platform addvm  <name> --instance_name <vm-name> \
    [--source_image Debian12] [--disk_size 20gb] [--swap_size Auto] \
    [--region us-central1] [--zone us-central1-a] \
    [--machine_type e2-micro] [--external_ip ephemeral]
dure-installer platform bindvm    <name> --instance_name <vm-name>
dure-installer platform listvm    <name>
dure-installer platform restartvm <name>
dure-installer platform delvm     <name>

# Firewall
dure-installer platform listfw <name>
dure-installer platform addfw  <name>   # stub — use GUI
dure-installer platform delfw  <name>   # stub — use GUI
dure-installer platform editfw <name>   # stub — use GUI
```

### DNS

```bash
dure-installer dns list
dure-installer dns add <domain> [--platform_name <name>] [--cdn_mode behindcdn|barehost]
# Note: dns add requires Cloudflare OAuth via browser — use GUI for first-time setup

dure-installer dns checkns       <domain>   # nameserver propagation
dure-installer dns checksettings <domain>   # A/CNAME record check
dure-installer dns httpscheck    <domain>   # HTTPS reachability check
```

### SSH

```bash
dure-installer ssh list
dure-installer ssh add    <user@host> [--password <pw>] [--private_key <path>] \
                            [--sudo_password <pw>] [--port 22]
dure-installer ssh delete <user@host>
dure-installer ssh check                    # connection check for all hosts

# Per-host diagnostics
dure-installer ssh checkhost    <user@host>
dure-installer ssh checkdocker  <user@host>
dure-installer ssh checkdure    <user@host>

# Per-host install / remove
dure-installer ssh installhost  <user@host>   # swap + nftables
dure-installer ssh installdocker <user@host>
dure-installer ssh removedocker  <user@host>
dure-installer ssh installdure   <user@host>
dure-installer ssh removedure    <user@host>

dure-installer ssh tunnel <user@host>         # stub — use GUI
```

### Mycart

```bash
dure-installer mycart list
dure-installer mycart add    <address> --admin_email <email> --admin_password <pw> \
                             [--platform_name <name>] [--ssh_host <user@host>]
dure-installer mycart delete <address>
dure-installer mycart crontab <address>

# Service diagnostics (requires ssh_host configured for site)
dure-installer mycart checkmycart      <address>   # config + last 200 log lines
dure-installer mycart checkxmppproxy   <address>   # Prosody config + logs
dure-installer mycart checkfail2banrs  <address>   # nft ruleset + fail2ban logs
```

### Keys

```bash
dure-installer key list [--password <master-pw>]
```

### Config

```bash
dure-installer config show          # dump active profile config.yml
dure-installer operation list       # show operation audit log
```

---

## Architecture

```mermaid
graph TD
    subgraph Entry["Entry Points"]
        DESKTOP["Desktop GUI\nLinux · macOS · Windows"]
        ANDROID["Android\napp.dure.installer"]
        CLI_E["CLI\nHeadless / Server"]
        WASM_E["WASM\nGuest Store"]
    end

    subgraph UI_L["UI  ·  egui 0.33 + eframe Material3"]
        TABS["Tabs\nplatform · ssh · dns · store"]
        DLG["Dialogs & Wizards"]
    end

    subgraph VM_L["ViewModel  ·  smol 2.0  actor channels"]
        ACTORS["Actors\nplatform · ssh · dns · mycart · session"]
    end

    subgraph CALC_L["Calc  ·  Business Logic"]
        BIZ["calc/\ndns · gcp · ssh · mycart\nkeyring · audit · crypt"]
        DB["Diesel 2.3\nSQLite / PostgreSQL"]
    end

    subgraph API_L["API  ·  ureq 2.12 · rustls 0.23 · russh 0.45"]
        GCP_A["GCP\ncompute · billing · dns · OAuth"]
        CF_A["Cloudflare\ndns · OAuth PKCE"]
        SSH_A["SSH\nrussh 0.45  pure Rust"]
        DNS_A["DNS Providers\nDuckDNS · Porkbun · GCP DNS"]
    end

    DESKTOP --> TABS & DLG
    ANDROID --> TABS & DLG
    WASM_E  --> TABS
    CLI_E   --> BIZ

    TABS & DLG --> ACTORS
    ACTORS     --> BIZ
    BIZ        --> DB
    BIZ        --> GCP_A & CF_A & SSH_A & DNS_A
```

**Platform support**

| Platform | GUI | CLI | Distribution |
|----------|-----|-----|--------------|
| Linux x86_64 | yes | yes | GitHub Releases |
| Linux aarch64 | — | yes | GitHub Releases |
| macOS (Intel + Apple Silicon) | yes | yes | GitHub Releases |
| Windows x86_64 | yes | yes | GitHub Releases |
| Android | yes | — | Google Play (`app.dure.installer`) |

---

## Ecosystem

| Project | Purpose |
|---------|---------|
| **[dure-installer](https://github.com/dure-one/dure-installer)** | Mycart & Prosody installer and manager (this project) |
| **[dure-responder](https://github.com/dure-one/dure-responder)** | Auto-responder for customer requests via workflow automation |
| **[dure-sijang](https://github.com/dure-one/dure-sijang)** | Customer shopping client for the Dure ecosystem |
| **[dure.one](https://dure.one)** | Business directory listing service |

---

## Contributing

See [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md) and [CREDITS.md](./CREDITS.md).

---

## Security

Report vulnerabilities via [SECURITY.md](./SECURITY.md).

---

## License

Dual-licensed under **MIT** OR **Apache-2.0** at your option.

See [LICENSE-MIT](./LICENSE-MIT) and [LICENSE-Apache-2.0](./LICENSE-Apache-2.0).

---

## Acknowledgments

Built with [egui](https://github.com/emilk/egui), [smol](https://github.com/smol-rs/smol), [russh](https://github.com/warp-tech/russh), [diesel](https://diesel.rs/), and [ureq](https://github.com/algesten/ureq).
