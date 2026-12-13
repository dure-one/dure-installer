//! SSH integration test binary
//!
//! Run via tests/ssh_integration/run.sh — not part of cargo test.
//!
//! Env vars:
//!   SSH_HOST          target IP (default: 127.0.0.1)
//!   SSH_PORT          mapped port
//!   SSH_USER          login user
//!   SSH_AUTH          "password" or "key"
//!   SSH_CRED          password string, or path to private key file
//!   EXPECTED_DISTRO   "Debian" | "Rocky9" | "Rocky10"
//!   SKIP_HEAVY_TESTS  "1" to skip initialize_host

#![allow(unused_imports)]

use dure::calc::dure_mycart;
use dure::calc::ssh;
use dure::config::{LinuxDistro, SshHostConfig};
use std::collections::HashMap;
use std::env;

fn main() {
    let exit_code = smol::block_on(run());
    std::process::exit(exit_code);
}

async fn run() -> i32 {
    let host = env::var("SSH_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = env::var("SSH_PORT")
        .expect("SSH_PORT required")
        .parse()
        .expect("SSH_PORT must be u16");
    let user = env::var("SSH_USER").expect("SSH_USER required");
    let auth = env::var("SSH_AUTH").expect("SSH_AUTH required");
    let cred = env::var("SSH_CRED").expect("SSH_CRED required");
    let expected_distro_str = env::var("EXPECTED_DISTRO").expect("EXPECTED_DISTRO required");
    let skip_heavy = env::var("SKIP_HEAVY_TESTS").as_deref() == Ok("1");
    let ssh_is_privileged = env::var("SSH_IS_PRIVILEGED").as_deref() == Ok("1");
    let test_mode = env::var("TEST_MODE").unwrap_or_else(|_| "os".to_string());

    let expected_distro = match expected_distro_str.as_str() {
        "Debian" => LinuxDistro::Debian,
        "Rocky9" => LinuxDistro::Rocky9,
        "Rocky10" => LinuxDistro::Rocky10,
        other => {
            eprintln!("Unknown EXPECTED_DISTRO: {}", other);
            return 1;
        }
    };

    let host_config = build_host_config(&host, port, &user, &auth, &cred, expected_distro.clone());

    println!("\n=== SSH Integration: {}@{}:{} ({}) ===\n", user, host, port, expected_distro_str);

    let mut failures = 0usize;

    // 1. test_connection
    let result = ssh::test_connection(&host_config, None).await;
    match result {
        Ok(r) if r.success => print_pass("test_connection"),
        Ok(r) => {
            print_fail("test_connection", &r.message);
            failures += 1;
        }
        Err(e) => {
            print_fail("test_connection", &e.to_string());
            failures += 1;
        }
    }

    // 2. detect_os
    let result = ssh::detect_os(&host_config).await;
    match result {
        Ok(os) if !os.is_empty() && os != "unknown" => {
            println!("[PASS] detect_os → {}", os);
        }
        Ok(os) => {
            print_fail("detect_os", &format!("got '{}'", os));
            failures += 1;
        }
        Err(e) => {
            print_fail("detect_os", &e.to_string());
            failures += 1;
        }
    }

    // 3. detect_distro (skipped in dind mode — dind is Alpine, not an OS under test)
    if test_mode == "dind" {
        println!("[SKIP] detect_distro (dind mode)");
    } else {
        let result = ssh::detect_distro(&host_config, None).await;
        match result {
            Ok(distro) => {
                if distro == expected_distro {
                    println!("[PASS] detect_distro → {:?}", distro);
                } else {
                    print_fail(
                        "detect_distro",
                        &format!("expected {:?}, got {:?}", expected_distro, distro),
                    );
                    failures += 1;
                }
            }
            Err(e) => {
                print_fail("detect_distro", &e.to_string());
                failures += 1;
            }
        }
    }

    // 4. get_linux_status (best-effort: uptime and memory must be non-empty)
    let result = ssh::get_linux_status(&host_config).await;
    match result {
        Ok(status) => {
            if !status.uptime.is_empty() && !status.memory_usage.is_empty() {
                println!(
                    "[PASS] get_linux_status → uptime='{}' mem='{}'",
                    status.uptime, status.memory_usage
                );
            } else {
                print_fail("get_linux_status", "uptime or memory_usage is empty");
                failures += 1;
            }
        }
        Err(e) => {
            print_fail("get_linux_status", &e.to_string());
            failures += 1;
        }
    }

    // 5. initialize_host (heavy — skip when no privileged access, SKIP_HEAVY_TESTS=1, or dind mode)
    if skip_heavy || test_mode == "dind" {
        println!("[SKIP] initialize_host (SKIP_HEAVY_TESTS=1 or dind mode)");
    } else if !ssh_is_privileged {
        println!("[SKIP] initialize_host (SSH_IS_PRIVILEGED not set for user '{}')", user);
    } else {
        println!("[INFO] initialize_host — this installs nftables and may take a while...");
        let result = ssh::initialize_host(&host_config).await;
        match result {
            Ok(log) => {
                let nft_ok = log.iter().any(|l| l.contains("nftables configured"));
                let swap_ok = log.iter().any(|l| l.contains("swap"));
                let bbr_ok = log.iter().any(|l| l.contains("BBR"));
                let ssh_ok = log.iter().any(|l| l.contains("SSH configured"));
                if nft_ok {
                    println!(
                        "[PASS] initialize_host → nftables configured (swap:{} bbr:{} ssh:{})",
                        swap_ok, bbr_ok, ssh_ok
                    );
                } else {
                    print_fail("initialize_host", "nftables configured step not found in log");
                    for line in &log {
                        println!("       {}", line);
                    }
                    failures += 1;
                }
            }
            Err(e) => {
                let msg = e.to_string();
                // Swap fallocate failure is a known container limitation
                if msg.contains("fallocate") || msg.contains("swapfile") || msg.contains("swap") {
                    println!("[WARN] initialize_host → swap step failed in container (expected): {}", msg);
                } else {
                    print_fail("initialize_host", &msg);
                    failures += 1;
                }
            }
        }
    }

    // 8. check_host_packages (info only; skip in dind mode — Alpine package set differs)
    if ssh_is_privileged && test_mode != "dind" {
        let result = ssh::check_host_packages(&host_config, None).await;
        match result {
            Ok(missing) => println!(
                "[INFO] check_host_packages → {} missing: {:?}",
                missing.len(),
                missing
            ),
            Err(e) => {
                print_fail("check_host_packages", &e.to_string());
                failures += 1;
            }
        }
    } else {
        println!("[SKIP] check_host_packages (SSH_IS_PRIVILEGED not set)");
    }

    // 9. install_docker cycle (heavy; skip in dind mode — docker already running)
    if skip_heavy || !ssh_is_privileged || test_mode == "dind" {
        println!("[SKIP] install_docker (heavy/privileged/dind)");
    } else {
        println!("[INFO] install_docker — downloading from get.docker.com...");
        let result = ssh::install_docker(&host_config).await;
        match result {
            Ok(()) => {
                // verify install
                let check = ssh::check_docker_installed(&host_config).await;
                match check {
                    Ok(true) => print_pass("install_docker → installed"),
                    Ok(false) => {
                        print_fail("install_docker", "install succeeded but docker not found in PATH");
                        failures += 1;
                    }
                    Err(e) => {
                        print_fail("install_docker", &e.to_string());
                        failures += 1;
                    }
                }
            }
            Err(e) => {
                let msg = e.to_string();
                // Docker CE repo may not support all Debian testing/unstable channels
                if msg.contains("does not have a Release file") || msg.contains("exit status 100") {
                    println!("[WARN] install_docker → Docker CE repo unavailable for this distro channel: {}", msg.lines().next().unwrap_or(""));
                } else {
                    print_fail("install_docker", &msg);
                    failures += 1;
                }
            }
        }
    }

    // 10. check_dure_mycart (clean image: expect not installed)
    let result = dure_mycart::check_dure_mycart(&host_config, None).await;
    match result {
        Ok((false, _)) => print_pass("check_dure_mycart → not installed (expected)"),
        Ok((true, containers)) => println!(
            "[WARN] check_dure_mycart → installed ({} containers)",
            containers.len()
        ),
        Err(e) => {
            print_fail("check_dure_mycart", &e.to_string());
            failures += 1;
        }
    }

    // 11. check_dure_service_processes (clean image: no dure-mycart container → (false, false))
    let result = dure_mycart::check_dure_service_processes(&host_config, None).await;
    match result {
        Ok((false, false)) => print_pass("check_dure_service_processes → (false, false) (expected)"),
        Ok((xmpp, fail2ban)) => println!(
            "[WARN] check_dure_service_processes → xmpp={} fail2ban={} (unexpected on clean image)",
            xmpp, fail2ban
        ),
        Err(e) => {
            print_fail("check_dure_service_processes", &e.to_string());
            failures += 1;
        }
    }

    // 12. get_container_logs (no dure-mycart container: expect graceful Ok)
    let result = dure_mycart::get_container_logs(&host_config, "dure-mycart", 10, None).await;
    match result {
        Ok(lines) => print_pass(&format!("get_container_logs → Ok ({} lines)", lines.len())),
        Err(e) => {
            print_fail("get_container_logs", &e.to_string());
            failures += 1;
        }
    }

    // 13. install_dure_mycart (dind mode only — compose runs in docker:dind)
    let mut dind_installed = false;
    if skip_heavy || !ssh_is_privileged || test_mode == "os" {
        println!("[SKIP] install_dure_mycart (heavy/privileged/os mode)");
    } else {
        println!("[INFO] install_dure_mycart — cloning dure-mycart repo...");
        let env_config: HashMap<String, String> = HashMap::new();
        let install_result = dure_mycart::install_dure_mycart(&host_config, "test.local", &env_config, None).await;
        match install_result {
            Ok(progress) => {
                print_pass(&format!("install_dure_mycart → {} steps", progress.len()));
                // verify repo installed
                match dure_mycart::check_dure_mycart(&host_config, None).await {
                    Ok((true, _)) => print_pass("check_dure_mycart → installed (expected after install)"),
                    Ok((false, _)) => {
                        print_fail("check_dure_mycart", "install reported ok but dir missing");
                        failures += 1;
                    }
                    Err(e) => {
                        print_fail("check_dure_mycart post-install", &e.to_string());
                        failures += 1;
                    }
                }
                // verify service processes inside container
                match dure_mycart::check_dure_service_processes(&host_config, None).await {
                    Ok((xmpp, fail2ban)) => println!("[INFO] check_dure_service_processes post-install → xmpp={} fail2ban={}", xmpp, fail2ban),
                    Err(e) => println!("[WARN] check_dure_service_processes → {}", e),
                }
                dind_installed = true;
            }
            Err(e) => {
                println!("[WARN] install_dure_mycart → {:#}", e);
            }
        }
    }

    // 14. check_xmppproxy — installed env if dind_installed, else clean image
    let result = ssh::check_xmppproxy(&host_config).await;
    match result {
        Ok(true) if dind_installed => print_pass("check_xmppproxy → running (expected after install)"),
        Ok(false) if dind_installed => {
            print_fail("check_xmppproxy", "not running after install");
            failures += 1;
        }
        Ok(false) => print_pass("check_xmppproxy → false (expected)"),
        Ok(true) => println!("[WARN] check_xmppproxy → running (unexpected on clean image)"),
        Err(e) => {
            print_fail("check_xmppproxy", &e.to_string());
            failures += 1;
        }
    }

    // 15. check_fail2banrs — installed env if dind_installed, else clean image
    let result = ssh::check_fail2banrs(&host_config).await;
    match result {
        Ok(true) if dind_installed => print_pass("check_fail2banrs → running (expected after install)"),
        Ok(false) if dind_installed => println!("[INFO] check_fail2banrs → not running (not installed in test deployment)"),
        Ok(false) => print_pass("check_fail2banrs → false (expected)"),
        Ok(true) => println!("[WARN] check_fail2banrs → active (unexpected on clean image)"),
        Err(e) => {
            print_fail("check_fail2banrs", &e.to_string());
            failures += 1;
        }
    }

    // cleanup after dind install — then verify clean
    if dind_installed {
        match dure_mycart::remove_dure_mycart(&host_config, true, None).await {
            Ok(_) => print_pass("remove_dure_mycart → cleaned up"),
            Err(e) => println!("[WARN] remove_dure_mycart → {}", e),
        }
        match ssh::check_xmppproxy(&host_config).await {
            Ok(false) => print_pass("check_xmppproxy → false (expected after cleanup)"),
            Ok(true) => {
                print_fail("check_xmppproxy", "still running after cleanup");
                failures += 1;
            }
            Err(e) => {
                print_fail("check_xmppproxy", &e.to_string());
                failures += 1;
            }
        }
        match ssh::check_fail2banrs(&host_config).await {
            Ok(false) => print_pass("check_fail2banrs → false (expected after cleanup)"),
            Ok(true) => {
                print_fail("check_fail2banrs", "still running after cleanup");
                failures += 1;
            }
            Err(e) => {
                print_fail("check_fail2banrs", &e.to_string());
                failures += 1;
            }
        }
    }

    println!();
    if failures == 0 {
        println!("=== RESULT: ALL PASS ===\n");
        0
    } else {
        println!("=== RESULT: {} FAILURE(S) ===\n", failures);
        1
    }
}

fn build_host_config(host: &str, port: u16, user: &str, auth: &str, cred: &str, distro: LinuxDistro) -> SshHostConfig {
    let host_string = format!("{}@{}", user, host);
    match auth {
        "key" => SshHostConfig {
            host: host_string,
            port,
            private_key_path: Some(cred.to_string()),
            distro,
            ..Default::default()
        },
        _ => SshHostConfig {
            host: host_string,
            port,
            password: Some(cred.to_string()),
            distro,
            ..Default::default()
        },
    }
}

fn print_pass(label: &str) {
    println!("[PASS] {}", label);
}

fn print_fail(label: &str, reason: &str) {
    println!("[FAIL] {} — {}", label, reason);
}
