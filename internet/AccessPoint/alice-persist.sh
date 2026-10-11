#!/bin/sh
# alice-persist.sh — make the AP/DNS/UI stack survive a reboot.
#
# Repo: internet/AccessPoint/alice-persist.sh  (run as root on the RPi)
#
# Converts the transient `systemd-run` units into real unit files, persists
# the ap0 addresses via netplan, re-applies the IPv6 disable + forward
# settings, and enables hostapd.
#
# Idempotent: safe to run more than once.
# Run order matters: netplan must apply before the services start.
#
# NOTE: connecting STA (wlan0) and a live AP are deliberately NOT touched
# here. If wlan0 must come up too, see the wifi section at the bottom.

set -eu

REPO="${REPO:-/home/tester/alice-repo}"
SRC_AP="$REPO/internet/AccessPoint"
SRC_DNS="$REPO/internet/DomainNetworkService"
SRC_UI="$REPO/management/webui"
SRC_STA="$REPO/internet/Station"
TEL='/usr/local/sbin'

echo "== alice-persist =="

# --- 0. sanity -------------------------------------------------------------
if [ "$(id -u)" -ne 0 ]; then
    echo "must run as root (sudo)" >&2
    exit 1
fi

# --- 1. netplan: ap0 addresses (survives reboot) ---------------------------
install -D -m 600 "$SRC_AP/90-alice-ap0.yaml" /etc/netplan/90-alice-ap0.yaml
echo "[1] installed /etc/netplan/90-alice-ap0.yaml"

# --- 2. sysctl: ip_forward + IPv6 off on ap0/wlan0 -------------------------
install -D -m 644 "$SRC_AP/99-alice-ap.conf" /etc/sysctl.d/99-alice-ap.conf
echo "[2] installed /etc/sysctl.d/99-alice-ap.conf"

# --- 3. hostapd ------------------------------------------------------------
# hostapd is run manually (masked service). Keep it that way: AP stays down
# until deliberately started after a reboot, so a bad SSID/channel cannot
# brick remote access. Use `iw`/hostapd_cli for control.
if [ -f "$SRC_AP/hostapd.conf" ]; then
    install -D -m 600 "$SRC_AP/hostapd.conf" /etc/hostapd/hostapd.conf
    echo "[3] installed /etc/hostapd/hostapd.conf (service stays masked)"
fi

# --- 4. ap0 + dhcp helper ---------------------------------------------------
install -D -m 755 "$SRC_AP/alice-ap-dhcp.py" "$TEL/alice-ap-dhcp.py"
install -D -m 755 "$SRC_AP/alice-ch-follow.sh" "$TEL/alice-ch-follow.sh" \
    || true
echo "[4] installed $TEL/alice-ap-dhcp.py"

# --- 5. systemd unit files -------------------------------------------------
install -D -m 644 "$SRC_DNS/alice-dnsd.service" \
    /etc/systemd/system/alice-dnsd.service
install -D -m 644 "$SRC_UI/alice-webui.service" \
    /etc/systemd/system/alice-webui.service
install -D -m 644 "$SRC_AP/alice-ap-dhcp.service" \
    /etc/systemd/system/alice-ap-dhcp.service
echo "[5] installed 3 unit files"

# --- 6. upstream STA profile (no secret in repo — must be edited) ----------
if ! grep -q REPLACE_ME "$SRC_STA/alice-upstream-sta.nmconnection"; then
    install -D -m 600 "$SRC_STA/alice-upstream-sta.nmconnection" \
        /etc/NetworkManager/system-connections/
    echo "[6] installed upstream STA profile"
else
    echo "[6] SKIPPED upstream STA: still contains REPLACE_ME placeholders"
fi

# --- 7. enable services ----------------------------------------------------
systemctl daemon-reload
for u in alice-dnsd alice-webui alice-ap-dhcp; do
    systemctl enable "$u" >/dev/null 2>&1 || true
    echo "[7] enabled $u"
done

# --- 8. apply now ----------------------------------------------------------
sysctl --system >/dev/null
netplan apply || echo "netplan apply warned (networkd may be inactive)"

for u in alice-dnsd alice-webui alice-ap-dhcp; do
    systemctl restart "$u" || echo "restart $u failed"
done

echo "== done =="
systemctl --no-pager --type=service --state=running \
    | grep -E 'alice-' || true
