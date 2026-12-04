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

**GCP 위에서 Mycart 전자상거래 백엔드와 Prosody XMPP 서버를 배포·관리 — DNS, SSH, 보안, 스토어 운영을 하나의 도구로.**

<table>
<tr><td><b>서버 배포</b></td><td>GCP Compute Engine VM 프로비저닝, 방화벽 규칙 설정, IP 및 과금 관리를 클라우드 콘솔 없이 처리합니다.</td></tr>
<tr><td><b>애플리케이션 설치</b></td><td>Mycart(REST API + 관리자 패널)와 Prosody XMPP를 설치하고 nginx, fail2ban-rs, nftables를 자동으로 구성합니다.</td></tr>
<tr><td><b>DNS 관리</b></td><td>Cloudflare, GCP Cloud DNS, DuckDNS, Porkbun을 통해 도메인 등록과 레코드(A, CNAME, SRV, TXT) 관리를 지원합니다. CDN 및 베어 호스트 모드 선택 가능.</td></tr>
<tr><td><b>보안 강화</b></td><td>GCE 방화벽 규칙, nftables 설정, fail2ban-rs 침입 차단, 암호화 키링(KeePass 형식)을 이용한 SSH 키 관리를 제공합니다.</td></tr>
<tr><td><b>스토어 운영</b></td><td>스토어 통계 조회, 크론탭 작업 관리, 서비스 로그(Mycart, XMPP 프록시, fail2ban-rs) 수집, SSH를 통한 원격 모니터링을 지원합니다.</td></tr>
<tr><td><b>GUI + CLI</b></td><td>Linux/macOS/Windows용 egui Material3 데스크탑 앱, 네이티브 Android 앱, 그리고 스크립팅과 서버 환경을 위한 헤드리스 CLI를 모두 제공합니다.</td></tr>
</table>

---

## 빠른 시작

### 사전 준비

- Rust nightly: `rustup default nightly`

### 릴리즈에서 설치

```bash
# Linux x86_64
wget https://github.com/dure-one/dure-installer/releases/latest/download/dure-linux-x86_64
chmod +x dure-linux-x86_64
sudo mv dure-linux-x86_64 /usr/local/bin/dure
```

### 소스에서 빌드

```bash
git clone https://github.com/dure-one/dure-installer.git
cd dure-installer
cargo build --release
```

### 첫 실행

```bash
# GUI 모드
dure-installer

# CLI 모드
dure-installer profile create mystore mypassword
dure-installer profile login  mystore mypassword
dure-installer platform list
```

---

## CLI 사용법

### 프로필

```bash
dure-installer profile create <name> <password>
dure-installer profile login  <name> <password>
dure-installer profile logout
dure-installer profile list
dure-installer profile delete <name>
```

### 플랫폼 (GCP)

```bash
dure-installer platform list
dure-installer platform add    <name> --gcp_project_id <project-id>
dure-installer platform del    <name>

# VM 생명 주기
dure-installer platform addvm  <name> --instance_name <vm-name> \
    [--source_image Debian12] [--disk_size 20gb] [--swap_size Auto] \
    [--region us-central1] [--zone us-central1-a] \
    [--machine_type e2-micro] [--external_ip ephemeral]
dure-installer platform bindvm    <name> --instance_name <vm-name>
dure-installer platform listvm    <name>
dure-installer platform restartvm <name>
dure-installer platform delvm     <name>

# 방화벽
dure-installer platform listfw <name>
dure-installer platform addfw  <name>   # 미구현 — GUI 사용
dure-installer platform delfw  <name>   # 미구현 — GUI 사용
dure-installer platform editfw <name>   # 미구현 — GUI 사용
```

### DNS

```bash
dure-installer dns list
dure-installer dns add <domain> [--platform_name <name>] [--cdn_mode behindcdn|barehost]
# 참고: dns add는 브라우저를 통한 Cloudflare OAuth가 필요합니다 — 최초 설정은 GUI 사용

dure-installer dns checkns       <domain>   # 네임서버 전파 확인
dure-installer dns checksettings <domain>   # A/CNAME 레코드 확인
dure-installer dns httpscheck    <domain>   # HTTPS 접근 가능 여부 확인
```

### SSH

```bash
dure-installer ssh list
dure-installer ssh add    <user@host> [--password <pw>] [--private_key <path>] \
                            [--sudo_password <pw>] [--port 22]
dure-installer ssh delete <user@host>
dure-installer ssh check                    # 전체 호스트 연결 확인

# 호스트별 진단
dure-installer ssh checkhost    <user@host>
dure-installer ssh checkdocker  <user@host>
dure-installer ssh checkdure    <user@host>

# 호스트별 설치 / 제거
dure-installer ssh installhost   <user@host>   # swap + nftables
dure-installer ssh installdocker <user@host>
dure-installer ssh removedocker  <user@host>
dure-installer ssh installdure   <user@host>
dure-installer ssh removedure    <user@host>

dure-installer ssh tunnel <user@host>          # 미구현 — GUI 사용
```

### Mycart

```bash
dure-installer mycart list
dure-installer mycart add    <address> --admin_email <email> --admin_password <pw> \
                             [--platform_name <name>] [--ssh_host <user@host>]
dure-installer mycart delete <address>
dure-installer mycart crontab <address>

# 서비스 진단 (사이트에 ssh_host가 설정되어 있어야 합니다)
dure-installer mycart checkmycart      <address>   # 설정 + 최근 로그 200줄
dure-installer mycart checkxmppproxy   <address>   # Prosody 설정 + 로그
dure-installer mycart checkfail2banrs  <address>   # nft 규칙셋 + fail2ban 로그
```

### 키 관리

```bash
dure-installer key list [--password <master-pw>]
```

### 설정

```bash
dure-installer config show          # 활성 프로필 config.yml 출력
dure-installer operation list       # 운영 감사 로그 출력
```

---

## 아키텍처

```mermaid
graph TD
    subgraph Entry["진입점"]
        DESKTOP["데스크톱 GUI\nLinux · macOS · Windows"]
        ANDROID["Android\napp.dure.installer"]
        CLI_E["CLI\n헤드리스 / 서버"]
        WASM_E["WASM\n게스트 스토어"]
    end

    subgraph UI_L["UI  ·  egui 0.33 + eframe Material3"]
        TABS["탭\nplatform · ssh · dns · store"]
        DLG["다이얼로그 & 위저드"]
    end

    subgraph VM_L["ViewModel  ·  smol 2.0  액터 채널"]
        ACTORS["액터\nplatform · ssh · dns · mycart · session"]
    end

    subgraph CALC_L["Calc  ·  비즈니스 로직"]
        BIZ["calc/\ndns · gcp · ssh · mycart\nkeyring · audit · crypt"]
        DB["Diesel 2.3\nSQLite / PostgreSQL"]
    end

    subgraph API_L["API  ·  ureq 2.12 · rustls 0.23 · russh 0.45"]
        GCP_A["GCP\ncompute · billing · dns · OAuth"]
        CF_A["Cloudflare\ndns · OAuth PKCE"]
        SSH_A["SSH\nrussh 0.45  순수 Rust"]
        DNS_A["DNS 프로바이더\nDuckDNS · Porkbun · GCP DNS"]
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

**플랫폼 지원**

| 플랫폼 | GUI | CLI | 배포 방법 |
|--------|-----|-----|-----------|
| Linux x86_64 | O | O | GitHub Releases |
| Linux aarch64 | — | O | GitHub Releases |
| macOS (Intel + Apple Silicon) | O | O | GitHub Releases |
| Windows x86_64 | O | O | GitHub Releases |
| Android | O | — | Google Play (`app.dure.installer`) |

---

## 에코시스템

| 프로젝트 | 역할 |
|---------|------|
| **[dure-installer](https://github.com/dure-one/dure-installer)** | Mycart & Prosody 설치·관리 도구 (현재 프로젝트) |
| **[dure-responder](https://github.com/dure-one/dure-responder)** | 워크플로우 자동화 기반 고객 요청 자동 응답기 |
| **[dure-sijang](https://github.com/dure-one/dure-sijang)** | Dure 에코시스템용 고객 쇼핑 클라이언트 |
| **[dure.one](https://dure.one)** | 사업체 디렉토리 리스팅 서비스 |

---

## 기여

[CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)와 [CREDITS.md](./CREDITS.md)를 참고하세요.

---

## 보안

취약점은 [SECURITY.md](./SECURITY.md)를 통해 신고해 주세요.

---

## 라이선스

**MIT** 또는 **Apache-2.0** 중 선택하여 사용할 수 있는 듀얼 라이선스입니다.

[LICENSE-MIT](./LICENSE-MIT) 및 [LICENSE-Apache-2.0](./LICENSE-Apache-2.0) 참조.

---

## 감사의 글

[egui](https://github.com/emilk/egui), [smol](https://github.com/smol-rs/smol), [russh](https://github.com/warp-tech/russh), [diesel](https://diesel.rs/), [ureq](https://github.com/algesten/ureq)를 기반으로 제작되었습니다.
