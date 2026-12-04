# dure CLI Test Report

**Date**: 2026-12-04  
**Binary**: `target/debug/dure-installer` (built with `cargo build`, default features)  
**Profile**: `2222` / `2222`  
**Build result**: ✅ Success (warnings only)

> **Note on binary name**: The compiled binary is `dure-installer`, not `dure`.
> All commands below use `dure` as the alias/installed name. When running from the build directory, substitute `./target/debug/dure-installer`.

---

## Legend

| Symbol | Meaning |
|--------|---------|
| ✅ PASS | Command works as expected |
| ⚠️ PARTIAL | Parses correctly; fails at external API (expected without credentials) |
| ❌ FAIL | Unexpected error, panic, or wrong syntax |
| 🔵 N/A | Not testable in this environment (GUI, live SSH, live GCP) |
| 🐛 BUG | Incorrect behavior detected |

---

## Build

| Step | Result | Notes |
|------|--------|-------|
| `cargo build` (default features) | ✅ | 29s, 64 warnings, no errors |
| `cargo build --no-default-features` | ❌ | 745 errors — CLI commands depend on `viewmodel` (gui-gated). Cannot build headless. |

> **Finding**: CLI is not separable from the GUI feature flag. `--no-default-features` breaks all DNS/SSH/mycart commands that use the ViewModel actor pattern.

---

## Profile Commands

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure profile list` | 0 | "No profiles found." | ✅ | |
| `dure profile create 2222 2222` | 0 | "✓ Profile '2222' created successfully" | ✅ | |
| `dure profile login 2222 2222` | 0 | "✓ Profile '2222' loaded" | ✅ | |
| `dure profile list` (after create) | 0 | "Available profiles: 1. 2222" | ✅ | |
| `dure profile delete 2222` | 0 | "✓ Profile '2222' deleted" | ✅ | |
| `dure profile list` (after delete) | 0 | "No profiles found." | ✅ | |
| `dure profile logout` | — | — | 🔵 N/A | Not tested (no active session needed) |

**Profile: 6/6 tested commands pass.**

---

## Platform Commands

The platform CLI uses a two-level routing model:
- `dure platform` → list all
- `dure platform add <name>` → add platform
- `dure platform <platform-name> <action>` → per-platform actions (via `external_subcommand`)

The commands `platform status`, `platform init`, `platform del` **do not exist** as direct subcommands.

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure platform` (no subcommand) | 0 | "No platforms configured" then table after add | ✅ | This is the equivalent of "status" |
| `dure platform add testplatform` | 0 | "✓ Platform 'testplatform' added successfully" | ✅ | Requires GUI for OAuth next step |
| `dure platform status` | 1 | "Platform 'status' not found" | ❌ | **Wrong command** — `status` treated as platform name. Use `dure platform` |
| `dure platform init <name>` | 1 | "Platform 'init' not found" | ❌ | **Wrong command** — OAuth/init is GUI-only. No CLI equivalent |
| `dure platform del <name>` | 1 | "Platform 'del' not found" | ❌ | **Wrong command** — correct syntax: `dure platform <name> delete` |
| `dure platform <name> delete` | — | Prompts "Type 'yes' to confirm" | ✅ | Interactive confirmation required |

**Corrections to documented commands:**
```
# WRONG                         # CORRECT
dure platform status         →  dure platform
dure platform init <name>    →  GUI only (dure gui → Platform tab)
dure platform del <name>     →  dure platform <name> delete
```

---

## DNS Commands

DNS commands require a Cloudflare access token set in the profile. All "No access token set" failures are **expected** without credentials.

Also note: `create-zone` requires `--account-id` (not positional), and `create-record` / `delete-record` take a **zone_id** (not a domain name) as the first argument.

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure dns` (no subcommand) | 0 | Full command reference | ✅ | Good help output |
| `dure dns list-zones` | 1 | "No access token set" | ⚠️ | Needs Cloudflare credentials |
| `dure dns create-zone test.example.com --account-id dummy` | 1 | "Creating zone... No access token set" | ⚠️ | Parses correctly, fails at API |
| `dure dns list-domains --account-id dummy` | 1 | "No access token set" | ⚠️ | Parses correctly, fails at API |
| `dure dns check-availability --account-id dummy example.com` | 1 | "No access token set" | ⚠️ | Parses correctly, fails at API |
| `dure dns create-record example.com A www 1.2.3.4` | 2 | "unexpected argument '1.2.3.4'" | ❌ | **Wrong syntax** — first arg must be `zone_id`, not domain. `A` must be `--record-type A` |
| `dure dns create-record <zone_id> --record-type A www 1.2.3.4` | 1 | "No access token set" | ⚠️ | Correct syntax, fails at API |
| `dure dns delete-record example.com <record-id>` | 1 | (passes parsing, fails at API) | ⚠️ | Note: first arg is zone_id not domain name |
| `dure dns register-domain --account-id dummy example.com --years 1` | 1 | "No access token set" | ⚠️ | Parses correctly, fails at API |

**Corrections to documented commands:**
```
# WRONG                                              # CORRECT
dure dns create-zone example.com                 →  dure dns create-zone example.com --account-id <id>
dure dns create-record example.com A www 1.2.3.4 →  dure dns create-record <zone_id> --record-type A www 1.2.3.4
dure dns create-record example.com TXT @ "..."   →  dure dns create-record <zone_id> --record-type TXT @ "..."
dure dns delete-record example.com <record-id>   →  dure dns delete-record <zone_id> <record_id>
```

---

## SSH Commands

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure ssh status` | 0 | "No SSH hosts configured." | ✅ | |
| `dure ssh add root@127.0.0.1 --pass testpass` | 0 | Tests connection (fails), adds anyway | ✅ | `--password` flag does not exist; correct flag is `--pass` |
| `dure ssh status` (after add) | 0 | Shows host with connection error | ✅ | Correctly shows auth failure |
| `dure ssh add root@192.168.1.1 --prvkey /tmp/key.pem` | 0 | "SSH host added successfully" | ✅ | `--key-file` flag does not exist; correct flag is `--prvkey` |
| `dure ssh del root@127.0.0.1` | 0 | "SSH host deleted successfully" | ✅ | |
| `dure ssh del root@192.168.1.1` | 0 | "SSH host deleted successfully" | ✅ | |
| `dure ssh init root@127.0.0.1` (after del) | 1 | "SSH host 'root@127.0.0.1' not found" | ✅ | Correctly requires host to be registered first |
| `dure ssh init <host>` (live) | 🔵 | — | 🔵 N/A | Not testable without real SSH target |

**Corrections to documented commands:**
```
# WRONG                                      # CORRECT
dure ssh add <host> --password <pw>      →  dure ssh add <host> --pass <pw>
dure ssh add <host> --key-file <path>    →  dure ssh add <host> --prvkey <path>
```

---

## Mycart Commands

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure mycart list` | 0 | "No mycart sites configured." | ✅ | |
| `dure mycart add test.local admin@test.com pass123` | 1 | DNS resolution fails (expected for fake domain) | ✅ | Requires live domain with running mycart instance |
| `dure mycart add ... --platform <id> --ssh-host <host>` | — | — | 🔵 N/A | Not testable without live infrastructure |
| `dure mycart list` (after failed add) | 0 | "No mycart sites configured." | ✅ | Correctly rolls back |
| `dure mycart stats test.local` | 1 | "Mycart site not found" | ✅ | Correct error when site not registered |
| `dure mycart logs test.local` | 0 | "Log fetching requires SSH... Coming soon" | ⚠️ | Feature not implemented in CLI; graceful message |
| `dure mycart crontab test.local` | 1 | "Mycart site not found in config" | ✅ | Correct error |
| `dure mycart del nonexistent` | 0 | "✓ Mycart site 'nonexistent' deleted" | 🐛 | **BUG** — reports success deleting non-existent site, exit 0 |

---

## Key Commands

The key commands use a KeePass database (`key.kdbx`) protected by the profile's `id_ed25519` key. On a fresh profile the keychain does not exist until initialized.

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure key status` (fresh profile) | 1 | "Failed to open KeePass database. Incorrect key" | ❌ | **First-run issue** — no onboarding / init flow; `key status` fails until a keychain is created |
| `dure key add test.example.com admin pass` | 1 | "Adding key to keyring..." then fails | ❌ | Same root cause as above — keychain not initialized |
| `dure key save keychain.kdbx` | 0 | "Keyring saved successfully" | ✅ | Exports existing keychain (or creates one) |
| `dure key del test.example.com` | 1 | "Deleting key from keyring..." then fails | ❌ | Keychain not accessible |
| `dure key load /tmp/keychain.kdbx` | 0 | "Keyring loaded successfully" | ✅ | Imports and installs keychain |
| `dure key status` (after save+load) | 1 | "Failed to open KeePass database. Incorrect key" | ❌ | **BUG** — save/load cycle does not fix access; key derivation inconsistent |
| `dure key save export keychain.kdbx` | 2 | Clap error: `export` not a valid subcommand | ❌ | **Wrong syntax** — no `export` subcommand |
| `dure key load import keychain.kdbx` | 2 | Clap error: `import` not a valid subcommand | ❌ | **Wrong syntax** — no `import` subcommand |

**Corrections to documented commands:**
```
# WRONG                              # CORRECT
dure key save export keychain.kdbx  →  dure key save keychain.kdbx
dure key load import keychain.kdbx  →  dure key load keychain.kdbx
```

> **Root cause of key status failures**: `key status` requires an already-valid KeePass database at `~/.config/dure_installer/<profile>/key.kdbx`. On a new profile this file doesn't exist. There is no `key init` command to create it. `key save` exports but `key status` still fails after the round-trip, suggesting a key derivation bug in the save→load cycle.

---

## Audit Commands

| Command | Exit | Output | Result | Notes |
|---------|------|--------|--------|-------|
| `dure audit status` | 0 | Table of recent actions (SSH add/del, platform ops) | ✅ | Correctly records CLI + GUI actions |
| `dure audit clear` (input: "no") | 0 | "This will permanently delete... Aborted." | ✅ | Correctly cancels on non-"yes" input |

---

## Summary

| Group | Tested | ✅ Pass | ⚠️ Partial (API) | ❌ Fail | 🐛 Bug |
|-------|--------|---------|-----------------|--------|--------|
| Profile | 6 | 6 | 0 | 0 | 0 |
| Platform | 6 | 2 | 0 | 3 | 0 |
| DNS | 9 | 1 | 7 | 1 | 0 |
| SSH | 7 | 6 | 0 | 0 | 0 |
| Mycart | 7 | 3 | 1 | 2 | 1 |
| Key | 8 | 2 | 0 | 5 | 1 |
| Audit | 2 | 2 | 0 | 0 | 0 |
| **Total** | **45** | **22** | **8** | **11** | **2** |

---

## Issues to Fix

### Critical

| # | Issue | Affected Command | Severity |
|---|-------|-----------------|---------|
| 1 | `key status` / `key add` / `key del` fail on fresh profile — no init flow | `dure key *` | HIGH |
| 2 | `key save` → `key load` round-trip doesn't restore working state | `dure key save/load` | HIGH |

### Medium

| # | Issue | Affected Command | Severity |
|---|-------|-----------------|---------|
| 3 | `mycart del` returns exit 0 for non-existent site | `dure mycart del` | MEDIUM |
| 4 | CLI cannot build headless (`--no-default-features`) — ViewModel gating | Build config | MEDIUM |
| 5 | `mycart logs` is a stub (always returns "coming soon") | `dure mycart logs` | MEDIUM |

### Documentation / API surface

| # | Issue | Correct Usage |
|---|-------|--------------|
| 6 | `platform status/init/del` don't exist as subcommands | `dure platform` / `dure platform <name> delete` |
| 7 | `dns create-record` takes `zone_id` not domain name | `dure dns create-record <zone_id> --record-type ...` |
| 8 | `dns create-zone` requires `--account-id` | `dure dns create-zone <domain> --account-id <id>` |
| 9 | `ssh add --password` / `--key-file` flags wrong | `--pass` / `--prvkey` |
| 10 | `key save export` / `key load import` invalid | `dure key save <path>` / `dure key load <path>` |
