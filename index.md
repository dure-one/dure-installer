---
layout: home
description: Deploy and manage Mycart e-commerce backend and Prosody XMPP server on GCP — DNS, SSH, security, and store operations from one tool.
alternates:
  - lang: ko
    url: /ko/
hero:
  name: dure-installer
  text: Deploy & manage Mycart on GCP
  tagline: DNS, SSH, security, and store operations from one tool.
  image:
    src: /assets/images/logo.svg
    alt: dure-installer
    width: 200
    height: 200
  actions:
    - theme: brand
      text: Get Started
      link: https://github.com/dure-one/dure-installer#quick-start
    - theme: alt
      text: GitHub
      link: https://github.com/dure-one/dure-installer
features:
  - title: Server Deployment
    details: Provision GCP Compute Engine VMs, configure firewall rules, manage IPs and billing — no cloud console required.
  - title: Application Install
    details: Install Mycart (REST API + admin panel) and Prosody XMPP, configure nginx, fail2ban-rs, and nftables automatically.
  - title: DNS Management
    details: Register domains and manage records (A, CNAME, SRV, TXT) via Cloudflare, GCP Cloud DNS, DuckDNS, or Porkbun.
  - title: Security Hardening
    details: GCE firewall rules, nftables config, fail2ban-rs intrusion prevention, SSH key management with encrypted keyring (KeePass format).
  - title: Store Operations
    details: View store stats, manage crontab jobs, fetch service logs (Mycart, XMPP proxy, fail2ban-rs), and monitor services remotely over SSH.
  - title: GUI + CLI
    details: Full egui Material3 desktop app on Linux/macOS/Windows, native Android app, and a headless CLI for scripting and servers.
---

## Downloads

| Arch | Windows | macOS | Linux | Android |
|:-----|:-------:|:-----:|:-----:|:-------:|
| x86_64 | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-x86_64.exe) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-x86_64-apple-darwin.tar.gz) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-x86_64-unknown-linux-musl.tar.gz) | [APK](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-all-signed.apk) |
| i686 | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-i686.exe) | — | — | — |
| aarch64 | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-aarch64.exe) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-aarch64-apple-darwin.tar.gz) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-aarch64-linux-android.tar.gz) | [APK](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-all-signed.apk) |
