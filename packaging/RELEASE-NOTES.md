# Easy Mouse Connect 0.4.3 preview

Easy Mouse Connect 0.4.3 improves recovery after sleep and Windows sign-in.

- Recover from eligible key and mouse-button releases missed while the Windows sign-in screen was active. After returning to the desktop, the app waits at least 300 ms before checking the tracked controls.
- Add **Restart app** to the **Input needs a local release** banner. If the banner stays up with all controls released, export diagnostics and use the button to reopen the app with your saved pairing.
- Skip missed reconnect, heartbeat, transfer-expiry and clipboard checks after long sleep periods.
- Include aggregate held-input counts at suspend and resume in diagnostic exports.

## Download and upgrade

Use `EasyMouseConnect-0.4.3-preview-setup.exe` to install on Windows 11 x64, or run a local copy of `easy-mouse-connect.exe`. Both require Microsoft Edge WebView2 Runtime. The installer uses the existing per-user **Easy Mouse Connect Preview** entry.

Quit both tray apps before updating. Install the same version on both PCs and keep each PC's saved identity and pairing. Versions 0.4.0 through 0.4.3 use the `EMC02` wire format. If either PC runs 0.3.7, update both together.

Use `SHA256SUMS.txt` to verify your download. The unsigned package may show a Windows publisher or reputation prompt. [Download and upgrade guide](https://github.com/bigsk1/easy-mouse-connect/blob/v0.4.3/docs/releases.md)

## Verification

The maintainer confirmed that crossing works after waking and signing in on the tested local 0.4.3 preview, with no recurring local release banner in that setup. The published installer is a separate CI build with its own checksums. [Sleep and wake test record](https://github.com/bigsk1/easy-mouse-connect/blob/v0.4.3/docs/manual-testing.md#confirmed-043-sleep-and-wake-check)
