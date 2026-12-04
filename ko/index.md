---
layout: home
description: GCP 위에서 Mycart 전자상거래 백엔드와 Prosody XMPP 서버를 배포·관리 — DNS, SSH, 보안, 스토어 운영을 하나의 도구로.
alternates:
  - lang: en
    url: /
hero:
  name: dure-installer
  text: GCP에서 Mycart 배포·관리
  tagline: DNS, SSH, 보안, 스토어 운영을 하나의 도구로.
  image:
    src: /assets/images/logo.svg
    alt: dure-installer
    width: 200
    height: 200
  actions:
    - theme: brand
      text: 시작하기
      link: https://github.com/dure-one/dure-installer#quick-start
    - theme: alt
      text: GitHub
      link: https://github.com/dure-one/dure-installer
features:
  - title: 서버 배포
    details: GCP Compute Engine VM 프로비저닝, 방화벽 규칙 설정, IP 및 과금 관리를 클라우드 콘솔 없이 처리합니다.
  - title: 애플리케이션 설치
    details: Mycart(REST API + 관리자 패널)와 Prosody XMPP를 설치하고 nginx, fail2ban-rs, nftables를 자동으로 구성합니다.
  - title: DNS 관리
    details: Cloudflare, GCP Cloud DNS, DuckDNS, Porkbun을 통해 도메인 등록과 레코드(A, CNAME, SRV, TXT) 관리를 지원합니다.
  - title: 보안 강화
    details: GCE 방화벽 규칙, nftables 설정, fail2ban-rs 침입 차단, 암호화 키링(KeePass 형식)을 이용한 SSH 키 관리를 제공합니다.
  - title: 스토어 운영
    details: 스토어 통계 조회, 크론탭 작업 관리, 서비스 로그 수집, SSH를 통한 원격 모니터링을 지원합니다.
  - title: GUI + CLI
    details: Linux/macOS/Windows용 egui Material3 데스크탑 앱, 네이티브 Android 앱, 헤드리스 CLI를 모두 제공합니다.
---

## 다운로드

| 아키텍처 | Windows | macOS | Linux | Android |
|:---------|:-------:|:-----:|:-----:|:-------:|
| x86_64 | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-x86_64.exe) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-x86_64-apple-darwin.tar.gz) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-x86_64-unknown-linux-musl.tar.gz) | [APK](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-all-signed.apk) |
| i686 | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-i686.exe) | — | — | — |
| aarch64 | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-aarch64.exe) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-aarch64-apple-darwin.tar.gz) | [GUI](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-aarch64-linux-android.tar.gz) | [APK](https://github.com/dure-one/dure-installer/releases/latest/download/dure-installer-all-signed.apk) |
