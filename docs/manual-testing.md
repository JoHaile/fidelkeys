# Manual verification checklist

Run these by hand on Windows 10 or 11 after changes that touch the Windows
shell, hooks, tray, panel or release packaging. Automated coverage lives in
`cargo test --workspace`.

1. Start `dist\FidelKeys.exe` (or `target\release\FidelKeys.exe`). Look for the
   green **ሰ** icon in the notification area (Windows 11: click `^` if it is
   in the overflow).
2. Open **Notepad**, click in the text area, type `selam ` → `ሰላም `.
3. Open a **browser**, click in a normal text field (search box, web form),
   type `selam ` → `ሰላም `.
4. Press `Ctrl+Shift+Space`; the icon becomes grey **A** and `selam ` types as
   plain English. Press it again; Amharic returns.
5. Right-click the tray icon → **Amharic - Power Ge'ez**; type `slame ` →
   `ሰላም `. Right-click → **English**.
6. Close FidelKeys (right-click → **Exit**) and start it again: it reopens in
   the mode you last chose. `%APPDATA%\FidelKeys\settings.txt` contains the
   keys listed in the README.
7. Left-click the tray icon: each click advances English → Phonetic (SERA) →
   Power Ge'ez → English, so both Amharic layouts are reachable from the tray.
8. Start FidelKeys a second time: an "already running" message appears.
9. Mid-word behavior: type `s`, hold Shift and press `a` → `ሳ`; type `si`,
   Backspace → `s` still pending, Backspace → buffer empty, Backspace →
   deletes the previous character in the document; `s` then Escape cancels
   silently.
10. Shortcut pass-through: type `s` then `Ctrl+C` → `ስ` is inserted and the
    selected text is copied.
11. Lone consonant: press `Shift+Q` once and stop → nothing for a moment, then
    ቅ appears (after about half a second). Press `Q` then `a` without pausing
    → ቃ. Type `s`, then click the mouse elsewhere in the text box → ስ appears
    at the old caret before the click moves it.
12. Right-click the tray icon → **Settings…**. The dark panel opens in the
    centre of the screen with a dark title bar and rounded corners (Windows
    11); a quiet note above the sidebar's status card explains the **−** and
    **✕** buttons. No balloon appears on opening.
13. On **General**, click the Try it box and type `selam `. Both rows convert
    the same keys live (SERA shows ሰላም, Power Ge'ez shows its own result) and
    nothing is typed into any other app. `Backspace` edits pending keys, `Esc`
    resets the box.
14. Switch mode with the segmented control; the tray icon and tooltip follow,
    and nothing is injected into the panel. Press the toggle hotkey while the
    panel is in front: the mode switches and, with notifications on, a balloon
    names the new mode.
15. On **Layouts**, pick either layout as default; the DEFAULT badge and the
    button move. Browse the key map, switch SERA/Power, and search `kwa`,
    `ሰ`, or `s` — rows filter as you type.
16. On **Hotkey**, click Change and press `Ctrl+Shift+Space`, then try a bare
    key (rejected with a message) and `Win+L` (accepted with a reserved
    warning); Esc or clicking outside cancels. Reset returns the default.
17. On **Behavior**, drag the pause delay to 1000 ms and check that a lone `q`
    outside the panel now waits about a second; turn click-commit off and check
    that a mouse click no longer commits pending text (the pause timer still
    does). Toggle notifications and Start with Windows, and confirm in
    `regedit` (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) that the
    `FidelKeys` value appears only while the switch is on.
18. On **About**, both buttons open the right folder/file. Resize the window,
    minimize with **−**: the panel disappears to the notification area with
    no balloon and FidelKeys keeps typing; right-click the tray icon →
    **Settings…** reopens it at the saved size. Close it with **✕**:
    FidelKeys quits (tray icon disappears). On a high-DPI display or second
    monitor, the text and controls stay crisp and the layout rescales.
19. In `settings.txt`, `panel_size` reflects the window size and all new keys
    are present; editing `commit_delay_ms=1500` clamps to 1000 on next start.
20. Switch pages and tabs: the sidebar and segmented pills slide, toggles
    animate their knobs, and the new page fades in. Turn Windows' **Animation
    effects** ("Show animations") off and repeat: changes happen instantly.
    After animations settle, Task Manager should show 0% CPU for FidelKeys
    (the animation timer is stopped when nothing is moving).
21. Release artifact: run `tools\build-release.ps1`, confirm
    `dist\SHA256SUMS.txt` matches `Get-FileHash dist\FidelKeys.exe`, check the
    exe's Properties → Details show `FidelKeys 0.1.0` and the icon, and start
    `dist\FidelKeys.exe` once to confirm it still runs and shows the green ሰ
    icon.
