#!/bin/sh
# Measures the release binary: time to first frame, idle CPU, and memory with the GPU path split out.
# Run inside the Nix shell, in a graphical session:
#   nix-shell project.nix --run "sh scripts/measure.sh [--seconds N]"      (default 60 s idle sample)
#   nix-shell project.nix --run "sh scripts/measure.sh --full"             (adds the glibc 2.27 build)
# Numbers from a VM or llvmpipe are NOT speed numbers (see docs/plans/todo-m0-gate.md).
set -e
cd "$(dirname "$0")/.."
SECS=60; FULL=
while [ $# -gt 0 ]; do case $1 in --seconds) SECS=$2; shift;; --full) FULL=1;; esac; shift; done
BIN=target/release/cadenza-app
[ -x "$BIN" ] || cargo build --release -p cadenza-app >&2
LOG=$(mktemp); trap 'kill $PID 2>/dev/null; rm -f "$LOG"' EXIT
"$BIN" --debug >"$LOG" 2>&1 &
PID=$!
sleep 6   # let start-up settle

echo "adapter:      $(grep -m1 'adapter in use' "$LOG" | sed 's/.*adapter in use: //')"
echo "first frame:  $(grep -m1 'first frame' "$LOG" | sed 's/.*first frame after //') (from the start of run(), includes the adapter check)"

# Memory (kB): total, anonymous, file-backed, and the part mapped from GPU drivers/libraries.
awk '
  /^Rss:/ { rss += $2; if (gpu) g += $2 }
  /^[0-9a-f]+-[0-9a-f]+ / { gpu = ($6 ~ /(\/dev\/dri|nvidia|libvulkan|vulkan|mesa|libgallium|libLLVM|libEGL|libGL|libdrm|iris|radeon|lvp)/) }
  END { printf "RSS total:    %d MB\n  of which GPU-path mappings (driver libraries and device memory): %d MB\n  everything else: %d MB\n", rss/1024, g/1024, (rss-g)/1024 }
' /proc/$PID/smaps
grep -E '^(RssAnon|RssFile|RssShmem):' /proc/$PID/status | tr -s ' \t' ' ' | tr '\n' ';'; echo

# Idle CPU over SECS seconds, as % of one core.
ticks() { awk '{print $14+$15}' /proc/$PID/stat; }
T0=$(ticks); sleep "$SECS"; T1=$(ticks)
HZ=$(getconf CLK_TCK)
awk -v a="$T0" -v b="$T1" -v hz="$HZ" -v s="$SECS" 'BEGIN { printf "idle CPU:     %.2f %% of one core over %d s\n", (b-a)/hz/s*100, s }'

if [ -n "$FULL" ]; then
  echo "glibc 2.27 build:"
  cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.27 -p cadenza-app 2>&1 | tail -3
fi
