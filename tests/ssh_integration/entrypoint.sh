#!/bin/bash
# Store address pool in daemon.json so restart doesn't need CLI flags
mkdir -p /etc/docker
echo '{"default-address-pools":[{"base":"192.168.100.0/16","size":24}]}' > /etc/docker/daemon.json
# Start dockerd in background (DinD — volumes resolve inside container, not on host)
dockerd > /var/log/dockerd.log 2>&1 &
# Start sshd in foreground (keeps container alive)
exec /usr/sbin/sshd -D -e
