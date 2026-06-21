#!/usr/bin/env bash

get_percent() {
    # upower
    if command -v upower > /dev/null; then
        local percent=$(upower -i "$(upower -e | grep -i battery)" 2>/dev/null | grep percentage | awk '{print $2}')
        [ -n "$percent" ] && echo "$percent" && return
    fi
    # acpi
    if command -v acpi > /dev/null; then
        local percent=$(acpi -b 2>/dev/null | grep -oP '\d+%' | head -1)
        [ -n "$percent" ] && echo "$percent" && return
    fi
    # sysfs
    for bat in /sys/class/power_supply/BAT*; do
        if [ -f "$bat/capacity" ]; then
            echo "$(cat "$bat/capacity")%"
            return
        fi
    done
    echo ""
}

get_percent
