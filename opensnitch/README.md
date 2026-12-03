# OpenSnitch: ask before Claude Code's commands reach the network

Prepared, not active: nothing in this folder is installed. OpenSnitch is a firewall for programs. It holds each new outgoing connection until a rule allows or denies it, and when no rule matches it asks you in a pop-up. Written for OpenSnitch 1.6.9, Ubuntu's package; the rule format may change in later versions.

## What the rules do

- `rules/000-local.json` allows every connection to this computer (127.x and ::1), so a name lookup through the local DNS resolver passes.
- `rules/900-not-claude-code.json` allows every process whose environment has no `CLAUDECODE` variable: the programs you run, the desktop, and Claude Code itself.

What is left are the commands Claude Code runs (it starts them with `CLAUDECODE=1`) and every program they start. When one of them connects to a host, the pop-up asks you. With no answer in 30 seconds, the connection is denied. An answer of Always is saved as a new rule in `/etc/opensnitchd/rules/`; a timed answer lasts only until the time runs out or the service restarts. Pick the host in the pop-up before answering Always: Always for curl alone lets every later curl from Claude Code through. Your answers affect only Claude Code's commands, because the two rules here are checked first and let everything else through.

## Limits

This stops careless network use by Claude Code's commands. It is not a barrier against an agent that tries to get past it; the box (`agent-box`) is that barrier.

- A command that clears the mark is let through: one started with `env -u CLAUDECODE` or `CLAUDECODE=`, or through a program that starts it with a fresh environment (`sudo`, `systemd-run`, cron).
- Any program running as you can connect to the pop-up window's socket (`/tmp/osui.sock`), so it can answer its own pop-ups or change the rules.
- A process that exits before OpenSnitch reads its environment counts as having none, and is let through.
- Other agents (opencode, pi, codex) set no such variable, and are let through.
- Containers are let through: Docker starts their processes, not Claude Code.
- Everything on this computer is let through: the local resolver, so a name lookup is never asked about and a DNS query can carry data out, and any local proxy or service, which can then connect on its behalf.
- Work Claude Code does while you are away may be denied: a session hook that pushes the vault, an MCP server it starts, a build that downloads.

## Turn it on

Run these yourself, one step at a time, from this repository's root, and check each result before the next.

1. Know the off switch first: `sudo systemctl stop opensnitch`. It lets every connection through until the next boot.
2. Install: `sudo apt install opensnitch python3-opensnitch-ui`. The service starts at once, with no rules and no pop-up window, and lets every connection through, so nothing changes yet. `systemctl is-active opensnitch` prints `active`.
3. Copy the rules: `sudo cp opensnitch/rules/*.json /etc/opensnitchd/rules/`. The service reads them without a restart. `sudo grep -E 'Error (parsing|compiling)' /var/log/opensnitchd.log` prints nothing.
4. Start the pop-up window: open OpenSnitch from the app menu. Its icon appears in the tray; tick **Autostart** in the icon's menu so it starts at login.
5. Test it: ask Claude Code to run `curl -sI https://example.org`. A pop-up names curl and example.org; deny it, and curl fails. Then run the same command in your own terminal: it works with no pop-up. Claude Code itself should get no pop-up, since its own process is started without the mark; if one names `claude` and anthropic.com, answer Always. If Claude Code's curl gets through with no pop-up, the rules do not work here (or curl uses a local proxy): run the off switch.
6. Only after step 5 works, deny Claude Code's commands also while the pop-up window is not running: `sudo sed -i 's/"DefaultAction": "allow"/"DefaultAction": "deny"/' /etc/opensnitchd/default-config.json`, then `sudo systemctl restart opensnitch`. `grep DefaultAction /etc/opensnitchd/default-config.json` shows `"deny"`. Before step 5 works this is risky: if a rule failed to load, it would deny every program while the window is closed.

## Turn it off

- Until the next boot: `sudo systemctl stop opensnitch`.
- For good: `sudo systemctl disable --now opensnitch`.
- Remove it: `sudo apt purge opensnitch python3-opensnitch-ui`. The package leaves `/etc/opensnitchd/rules/` behind, with the two rules from step 3 and your Always answers, and a new install would use them again; delete the folder with `sudo rm -r /etc/opensnitchd/rules` if you do not want that.

To cut every connection at once in a panic, `nmcli networking off` still works, with or without OpenSnitch.
