#!/bin/sh
# The agent-watch log in a terminal, one coloured record per line.
# No argument: the whole log in a pager, oldest first; G jumps to the newest. -f: new records as they come; Ctrl+C stops.
LOG_DIR=/var/log/agent-watch
LOG_FILE=agent-watch.jsonl
FOLLOW_FROM=20  # at most this many of the newest records, from the current file, before the new ones

no_log() {
  echo "No agent-watch log to show in $LOG_DIR: is agent-watch installed, and are you in the adm group?"
  echo "Press Enter to close."
  read -r _
  exit 1
}

if [ "$1" = "-f" ]; then
  [ -r "$LOG_DIR/$LOG_FILE" ] || no_log
  # -F opens the new file after each rotation; its notices about that would land between the records.
  tail -n "$FOLLOW_FROM" -F "$LOG_DIR/$LOG_FILE" 2>/dev/null | jq -C -c --unbuffered .
  exit
fi
# The file names are agent-watch's own, without spaces: ls -tr puts them oldest first.
files=$(cd "$LOG_DIR" 2>/dev/null && ls -tr "$LOG_FILE"* 2>/dev/null)
[ -n "$files" ] || no_log
cd "$LOG_DIR" || exit 1
# shellcheck disable=SC2086
zcat -f $files | jq -C -c . | less -R
