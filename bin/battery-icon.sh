#!/usr/bin/env bash

get_state() {
    # upower
    if command -v upower > /dev/null; then
        local state=$(upower -i "$(upower -e | grep -i battery)" 2>/dev/null | grep state | awk '{print $2}')
        [ "$state" = "charging" ] && echo "" && return
        [ "$state" = "discharging" ] && echo "󱊣" && return
        [ -n "$state" ] && echo "󱊣" && return
    fi
    # acpi
    if command -v acpi > /dev/null; then
        local output=$(acpi -b 2>/dev/null)
        if [ -n "$output" ]; then
            echo "$output" | grep -q "Charging" && echo "" || echo "󱊣"
            return
        fi
    fi
    # sysfs
    for bat in /sys/class/power_supply/BAT*; do
        if [ -f "$bat/status" ]; then
            local status=$(cat "$bat/status")
            [ "$status" = "Charging" ] && echo "" && return
            echo "󱊣" && return
        fi
    done
    # No battery
    echo ""
}

get_state
