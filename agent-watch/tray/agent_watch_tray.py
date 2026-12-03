"""GTK, AppIndicator and Notify glue; the logic lives in alerts.py."""
import os
import subprocess

import gi  # type: ignore[import-not-found]

gi.require_version("Gtk", "3.0")
gi.require_version("AyatanaAppIndicator3", "0.1")
gi.require_version("Notify", "0.7")
import alerts
import network
from gi.repository import (  # type: ignore[import-not-found]
    AyatanaAppIndicator3 as AppIndicator,
)
from gi.repository import GLib, Gtk, Notify

import constants as c

HOME = os.path.expanduser("~")


class Tray:
    def __init__(self):
        self.follower = alerts.Follower()
        self.network = network.Network()
        self.seen = c.UNSEEN_START
        self.records = []
        self.running = None
        self.shown = None
        self.indicator = AppIndicator.Indicator.new(
            c.APP_ID, c.ICON_OK, AppIndicator.IndicatorCategory.APPLICATION_STATUS)
        self.indicator.set_status(AppIndicator.IndicatorStatus.ACTIVE)
        # Built once: refresh only relabels and hides slots, since a new menu closes an open one.
        self.status = self.item("")
        self.net_slots = [self.item("") for _ in range(c.NET_ITEMS)]
        self.net_empty = self.item(c.MENU_NETWORK_EMPTY)
        self.record_slots = [self.item("") for _ in range(c.MENU_RECORDS)]
        self.indicator.set_menu(self.build_menu())

    def poll(self):
        self.records = (self.records + self.follower.poll())[-c.RECORDS_KEPT:]
        self.network.poll()
        was_running = self.running
        self.running = subprocess.call(c.SYSTEMCTL_CMD) == 0
        if was_running is not None and was_running != self.running:
            self.notify(c.NOTE_STARTED if self.running else c.NOTE_STOPPED, "")
        self.refresh()
        return True

    def notify(self, title, body):
        Notify.Notification.new(title, body, c.ICON_UNSEEN).show()

    def refresh(self):
        count = len(alerts.unseen(self.records, self.seen))
        # an unreadable log is as blind as a stopped service
        denied = self.follower.denied or self.network.follower.denied
        state = (self.running, count, len(self.records), denied, tuple(self.network.items))
        if state == self.shown:
            return
        self.shown = state
        icon = alerts.icon_name(self.running and not denied, count)
        self.indicator.set_icon_full(icon, c.APP_NAME)
        self.status.set_label(alerts.status_text(self.running, count, denied))
        net_lines = [c.MENU_RECORD.format(time=alerts.local_time(time, c.TIME_FORMAT_SECONDS), line=line)
                     for time, line, _key in reversed(self.network.items)]
        self.fill(self.net_slots, net_lines)
        self.net_empty.set_visible(not net_lines)
        self.fill(self.record_slots, [
            c.MENU_RECORD.format(time=alerts.local_time(r["time"]), line=alerts.line_text(r, HOME))
            for r in reversed(self.records[-c.MENU_RECORDS:])])

    @staticmethod
    def fill(items, lines):
        for item, (label, visible) in zip(items, alerts.slots(lines, len(items))):
            item.set_label(label)
            item.set_visible(visible)

    def build_menu(self):
        menu = Gtk.Menu()
        menu.append(self.status)
        sub = Gtk.Menu()
        for item in [*self.net_slots, self.net_empty]:
            sub.append(item)
        network = self.item(c.MENU_NETWORK, sensitive=True)
        network.set_submenu(sub)
        menu.append(network)
        for item in self.record_slots:
            menu.append(item)
        menu.append(Gtk.SeparatorMenuItem())
        mark = self.item(c.MENU_MARK_SEEN, sensitive=True)
        mark.connect("activate", self.mark_seen)
        menu.append(mark)
        for label, command in ((c.MENU_OPEN_LOG, c.SHOW_LOG_CMD), (c.MENU_FOLLOW_LOG, c.FOLLOW_LOG_CMD)):
            item = self.item(label, sensitive=True)
            item.connect("activate", self.run_in_terminal, command)
            menu.append(item)
        menu.show_all()
        return menu

    @staticmethod
    def item(label, sensitive=False):
        item = Gtk.MenuItem(label=label)
        item.set_sensitive(sensitive)
        return item

    def run_in_terminal(self, _item, command):
        try:
            GLib.spawn_async(command, flags=GLib.SpawnFlags.SEARCH_PATH)  # GLib reaps the terminal
        except GLib.Error as error:
            self.notify(c.NOTE_NO_TERMINAL, error.message)

    def mark_seen(self, _item):
        if self.records:
            self.seen = max(r["time"] for r in self.records)
        self.refresh()


def main():
    Notify.init(c.APP_NAME)
    tray = Tray()
    tray.poll()
    GLib.timeout_add_seconds(c.POLL_SECONDS, tray.poll)
    Gtk.main()


if __name__ == "__main__":
    main()
