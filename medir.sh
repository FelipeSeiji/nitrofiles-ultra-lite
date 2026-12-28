#!/bin/bash
set -eu
"$(dirname "$0")/nitrofiles" "${1:-.}" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
sleep .5
awk '/^(Rss|Pss):/{print} /^Private_(Clean|Dirty):/{s+=$2} END{print "USS:",s,"KiB"}' /proc/$pid/smaps_rollup
a=$(awk '{print $14+$15}' /proc/$pid/stat)
sleep 2
b=$(awk '{print $14+$15}' /proc/$pid/stat)
echo "Ticks de CPU em 2 segundos: $((b-a))"
