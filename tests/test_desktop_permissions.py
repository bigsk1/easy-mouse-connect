"""Keep the local WebView's command permissions in sync with its Rust handlers."""

import json
from pathlib import Path
import re
import unittest


DESKTOP = Path(__file__).resolve().parents[1] / "apps" / "desktop"


class DesktopPermissionsTest(unittest.TestCase):
    def test_main_window_can_call_each_registered_app_command(self):
        source = (DESKTOP / "src" / "main.rs").read_text(encoding="utf-8")
        handlers = re.search(r"tauri::generate_handler!\[([^\]]+)\]", source)
        self.assertIsNotNone(handlers, "Could not find the desktop command handlers")
        commands = {name.strip() for name in handlers[1].split(",") if name.strip()}

        build = (DESKTOP / "build.rs").read_text(encoding="utf-8")
        manifest = re.search(r"\.commands\(&\[([^\]]+)\]", build)
        self.assertIsNotNone(manifest, "Could not find the Tauri app command manifest")
        self.assertEqual(commands, set(re.findall(r'"([a-z_]+)"', manifest[1])))

        capability = json.loads(
            (DESKTOP / "capabilities" / "main.json").read_text(encoding="utf-8")
        )
        self.assertEqual(capability["windows"], ["main"])
        self.assertEqual(
            {f"allow-{command.replace('_', '-')}" for command in commands},
            {permission for permission in capability["permissions"] if permission.startswith("allow-")},
        )
