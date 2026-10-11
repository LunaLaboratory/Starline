#!/bin/sh
# alice-ch-follow: align AP channel to STA channel via CSA (no restart).
# Manual run for now (automation in Phase 9). No secrets inside.
set -u
STA_FREQ=$(iw dev wlan0 link 2>/dev/null | grep -oE 'freq: [0-9.]+' | grep -oE '[0-9.]+' | head -1)
AP_FREQ=$(hostapd_cli -i ap0 status 2>/dev/null | grep -E '^freq=' | cut -d= -f2)
if [ -z "$STA_FREQ" ]; then
    echo "STA not connected, nothing to do"
    exit 0
fi
if [ -z "$AP_FREQ" ]; then
    echo "AP status unreadable"
    exit 1
fi
if [ "$STA_FREQ" = "$AP_FREQ" ]; then
    echo "already aligned at $AP_FREQ"
    exit 0
fi
echo "switching AP $AP_FREQ -> $STA_FREQ"
hostapd_cli -i ap0 chan_switch 5 "$STA_FREQ"
