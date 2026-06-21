#!/usr/bin/env bash

# Method 1: Check if connected to any network
if nmcli -t -f GENERAL.STATE dev show wlan0 2>/dev/null | grep -q "disconnected"; then
    echo "󰖪"
else
    echo "󰖩"
fi
