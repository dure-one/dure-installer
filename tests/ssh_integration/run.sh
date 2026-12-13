#!/usr/bin/env bash
# SSH integration tests: spins up Docker containers and runs ssh-integration-test binary.
# Usage: bash tests/ssh_integration/run.sh [--skip-heavy]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
KEY_FILE="/tmp/dure_ssh_integration_test_key"
SKIP_HEAVY="${SKIP_HEAVY_TESTS:-0}"
DEBUG_LOGS="${DEBUG_LOGS:-0}"
DISTRO="${DISTRO:-}"  # filter: e.g. DISTRO=dind to run only dind
OVERALL_PASS=true

for arg in "$@"; do
  case "$arg" in
    --skip-heavy) SKIP_HEAVY=1 ;;
  esac
done

# ── cleanup ────────────────────────────────────────────────────────────────────
cleanup() {
  echo ""
  echo "── cleanup ──"
  for name in dure-sshtest-debian13 dure-sshtest-debian14 dure-sshtest-rocky9 dure-sshtest-rocky10 dure-sshtest-dind; do
    docker rm -f "$name" 2>/dev/null && echo "  removed $name" || true
  done
  rm -f "$KEY_FILE" "${KEY_FILE}.pub" "$SCRIPT_DIR/authorized_keys"
}
trap cleanup EXIT

# ── build binary ──────────────────────────────────────────────────────────────
echo "── building ssh-integration-test ──"
cd "$REPO_ROOT"
cargo build --bin ssh-integration-test 2>&1
BINARY="$REPO_ROOT/target/debug/ssh-integration-test"

# ── generate key pair for debian14 ────────────────────────────────────────────
echo "── generating test SSH key ──"
rm -f "$KEY_FILE" "${KEY_FILE}.pub"
ssh-keygen -t ed25519 -f "$KEY_FILE" -N "" -q
cp "${KEY_FILE}.pub" "$SCRIPT_DIR/authorized_keys"
chmod 600 "$KEY_FILE"

# ── wait_for_sshd helper ──────────────────────────────────────────────────────
wait_for_sshd() {
  local port="$1"
  local retries="${2:-30}"
  echo -n "  waiting for sshd on port $port"
  while ! nc -z 127.0.0.1 "$port" 2>/dev/null; do
    retries=$((retries - 1))
    if [ "$retries" -le 0 ]; then
      echo " TIMEOUT"
      return 1
    fi
    echo -n "."
    sleep 1
  done
  # extra 1s for sshd to finish initialising after port opens
  sleep 1
  echo " ready"
}

# ── run_distro: build image, start container, run binary, tear down ───────────
run_distro() {
  local name="$1"       # e.g. debian13
  local dockerfile="$2" # e.g. Dockerfile.debian13
  local user="$3"       # e.g. root
  local auth="$4"       # password | key
  local cred="$5"       # password string or key file path
  local distro="$6"     # Debian | Rocky9 | Rocky10
  local privileged="$7" # 1 if root or has sudo
  local test_mode="${8:-os}" # os | dind

  # Skip if DISTRO filter set and doesn't match
  [ -n "$DISTRO" ] && [ "$DISTRO" != "$name" ] && return

  echo ""
  echo "════════════════════════════════════════════════════════"
  echo " Distro: $name"
  echo "════════════════════════════════════════════════════════"

  # Pick a free port
  local port
  port=$(python3 -c "import socket; s=socket.socket(); s.bind(('',0)); print(s.getsockname()[1]); s.close()")

  echo "  building image dure-sshtest-$name ..."
  docker build -t "dure-sshtest-$name" \
    -f "$SCRIPT_DIR/$dockerfile" \
    "$SCRIPT_DIR/" \
    --quiet

  echo "  starting container on port $port ..."
  local tmpfs_opt=""
  [ "$test_mode" = "dind" ] && tmpfs_opt="--tmpfs /var/lib/docker:rw,nosuid,nodev,exec,size=4g"
  docker run -d \
    --name "dure-sshtest-$name" \
    -p "${port}:22" \
    --privileged \
    ${tmpfs_opt:+$tmpfs_opt} \
    "dure-sshtest-$name" \
    > /dev/null

  local sshd_wait=30
  [ "$test_mode" = "dind" ] && sshd_wait=90
  wait_for_sshd "$port" "$sshd_wait" || {
    echo "[FAIL] $name — sshd never became ready"
    OVERALL_PASS=false
    docker rm -f "dure-sshtest-$name" 2>/dev/null || true
    return
  }

  local exit_code=0
  SSH_HOST=127.0.0.1 \
  SSH_PORT="$port" \
  SSH_USER="$user" \
  SSH_AUTH="$auth" \
  SSH_CRED="$cred" \
  EXPECTED_DISTRO="$distro" \
  SKIP_HEAVY_TESTS="$SKIP_HEAVY" \
  SSH_IS_PRIVILEGED="$privileged" \
  TEST_MODE="$test_mode" \
  RUST_LOG="$([ "$DEBUG_LOGS" = "1" ] && echo debug || echo warn)" \
    "$BINARY" || exit_code=$?

  docker rm -f "dure-sshtest-$name" > /dev/null 2>&1 || true

  if [ "$exit_code" -ne 0 ]; then
    OVERALL_PASS=false
  fi
}

# ── distro matrix ─────────────────────────────────────────────────────────────
# name      dockerfile             user    auth      cred               distro   priv  mode
run_distro  debian13  Dockerfile.debian13  root    password  changeme           Debian   1    os
run_distro  debian14  Dockerfile.debian14  devuser key       "$KEY_FILE"        Debian   1    os
run_distro  rocky9    Dockerfile.rocky9    root    password  rockypassword      Rocky9   1    os
run_distro  rocky10   Dockerfile.rocky10   root    password  changeme           Rocky10  1    os
# DinD: docker:dind-based container for install_dure_mycart (compose) test
run_distro  dind      Dockerfile.dind      root    password  changeme           Debian   1    dind

# ── summary ───────────────────────────────────────────────────────────────────
echo ""
echo "════════════════════════════════════════════════════════"
if $OVERALL_PASS; then
  echo " OVERALL: ALL DISTROS PASS"
  echo "════════════════════════════════════════════════════════"
  exit 0
else
  echo " OVERALL: ONE OR MORE DISTROS FAILED"
  echo "════════════════════════════════════════════════════════"
  exit 1
fi
