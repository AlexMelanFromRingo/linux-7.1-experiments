#!/bin/bash
# PID 1 for the rootfs *networking* demo on the modern kernel.
mount -t proc  proc /proc 2>/dev/null
mount -t sysfs sys  /sys  2>/dev/null
echo
echo "================ NETWORKING ON 7.1-modern (virtio-net) ================"
ip link set lo up

# Without udev the NIC keeps its kernel name (eth0); detect it generically.
IF=$(ls /sys/class/net | grep -v '^lo$' | head -1)
echo "[net] NIC = $IF"
ip link set "$IF" up

# QEMU user-mode NAT defaults: guest 10.0.2.15/24, gateway 10.0.2.2, DNS 10.0.2.3
ip addr add 10.0.2.15/24 dev "$IF"
ip route add default via 10.0.2.2
echo "nameserver 10.0.2.3" > /etc/resolv.conf

echo "--- ip addr ---";  ip -brief addr
echo "--- ip route ---"; ip route
echo "--- virtio_net driver ---"; dmesg | grep -i virtio_net | head -3
echo "--- internet reachability test ---"
/netdemo
echo "================ done, powering off ================"
echo
/kpoweroff
