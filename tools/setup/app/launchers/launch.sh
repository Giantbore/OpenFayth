#!/bin/sh
# OpenFayth on a 64-bit ARM Linux handheld with SDL2 and OpenGL ES. Put your disc image in this folder, named
# game.iso (or game.iso.001, game.iso.002... on a FAT32 card).
cd "$(dirname "$0")" || exit 1
export LD_LIBRARY_PATH="$PWD${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export HOME="$PWD"
# Some firmwares keep SDL2 outside of the usual folders.
[ -d /usr/trimui/lib ] && LD_LIBRARY_PATH="$LD_LIBRARY_PATH:/usr/trimui/lib"
export FFX_ISO="$PWD/game.iso"
# 1: keep a log of each run in this folder, to help the project. 0: write none.
KEEP_LOGS=@LOGS@
LOG=/dev/null
[ "$KEEP_LOGS" = 1 ] && LOG="log_$(date +%Y%m%d%H%M%S).txt"
export FFX_KEEP_LOGS="$KEEP_LOGS"
[ -f "$FFX_ISO" ] || [ -f "$FFX_ISO.001" ] || { echo "Disc image missing: $FFX_ISO" | tee "$LOG"; exit 1; }
export FFX_GLES=1 FFX_NATIVE_SCALE=1 FFX_PLAY_FULLSCREEN=1 FFX_PLAY_QUIT_PAD=1 FFX_PLAY_STATS_STDOUT=1
# Full processor speed while playing, then the previous setting.
G=/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor
BEFORE=$(cat "$G" 2>/dev/null)
[ -n "$BEFORE" ] && { echo performance > "$G"; } 2>/dev/null
chmod +x ./ffx-play 2>/dev/null
./ffx-play > "$LOG" 2>&1
CODE=$?
# An update installed from the menu that cannot start is taken back (ffx-play.trial goes at its first picture).
if [ "$CODE" != 0 ] && [ -f ffx-play.trial ] && [ -f ffx-play.old ]; then
  mv -f ffx-play.old ffx-play && rm -f ffx-play.trial
  FFX_UPDATE_FAILED=1 ./ffx-play >> "$LOG" 2>&1
  CODE=$?
fi
echo "exit code: $CODE" >> "$LOG"
[ -n "$BEFORE" ] && { echo "$BEFORE" > "$G"; } 2>/dev/null
exit 0
