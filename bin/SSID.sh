#!/usr/bin/env bash
# nmcli
if command -v nmcli >/dev/null 2>&1; then
    ssid=$(nmcli -t -f ACTIVE,SSID dev wifi 2>/dev/null | grep '^yes' | head -1 | cut -d: -f2)
    [ -n "$ssid" ] && echo "${ssid}" && exit 0
fi
# iwgetid
if command -v iwgetid >/dev/null 2>&1; then
    ssid=$(iwgetid -r 2>/dev/null)
    [ -n "$ssid" ] && echo "${ssid}" && exit 0
fi
# iw
if command -v iw >/dev/null 2>&1; then
    ssid=$(iw dev 2>/dev/null | grep 'ssid' | head -1 | awk '{print $2}')
    [ -n "$ssid" ] && echo "${ssid}" && exit 0
fi
# wpa_cli
if command -v wpa_cli >/dev/null 2>&1; then
    ssid=$(wpa_cli status 2>/dev/null | grep '^ssid=' | cut -d= -f2)
    [ -n "$ssid" ] && echo "${ssid}" && exit 0
fi
# Fallback: any wireless interface up?
if ip link show 2>/dev/null | grep -q 'wl.*state UP'; then
    echo "WiFi" && exit 0
fi
exit 0
