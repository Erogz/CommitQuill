# <img src="docs/icons/accessibility.png" width="22" height="22" alt="" />&nbsp;Accessibility

CommitQuill is designed for quick keyboard use: a global shortcut opens the window, and the message editor takes focus. This page states what works today, where the app falls short, and how to report a barrier. It describes the current release. The version is shown in the app footer.

## <sub><img src="docs/icons/check-circle.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Commitment

- The main flow works from the keyboard: open the window, choose a folder, generate a message, edit it, and open or close settings.
- Every control exposes a name, a role and, where it has one, a state in the accessibility tree. Switches report on or off, dropdowns report their current value.
- Text is checked against WCAG 2.2 level AA contrast targets.
- Motion is short, never loops, and is turned off when the desktop reports a reduced motion preference.
- The app never commits, pushes or sends a diff anywhere on its own. There is no time limit, no auto dismiss and no flashing content.
- A missing keyboard path or a wrong screen reader announcement is treated as a bug, not as a feature request.

## <sub><img src="docs/icons/monitor.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Supported environments

| | Windows | Linux |
| --- | --- | --- |
| Version | Windows 11 x64 | x64, X11 and Wayland sessions |
| Toolkit | Rust, Slint 1.19, software renderer | Same |
| Accessibility layer | AccessKit through the Slint winit backend | AccessKit through the Slint winit backend |
| Font | Segoe UI Variable Text | System UI font from fontconfig |

The window opens at 760 x 700 pixels, can be resized, and stops at 640 x 560. The layout follows the display scale factor, so a 150 percent system scale makes the whole window larger.

## <sub><img src="docs/icons/keyboard.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Keyboard

| Key | Action |
| --- | --- |
| `Ctrl+Alt+G` | Open or close the window from anywhere |
| `Ctrl+O` | Choose a project folder |
| `Ctrl+Enter` | Generate a message when changes are present |
| `Ctrl+,` | Open the settings screen |
| `Esc` | Close the settings screen |
| `Ctrl+C` | Copy the selected text in the message editor |

Focus is drawn as a teal outline, and the message editor switches to a lighter background when it has focus. Choosing a menu item or closing the settings screen returns focus to the message editor, so typing can continue.

## <sub><img src="docs/icons/speaker.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Screen readers

Buttons, switches, dropdowns and text fields expose roles and names through AccessKit. The `Check for updates` switch reports its checked state, each dropdown reports its selected value, and the `RECENT COMMITS` header is a named button that opens or closes the timeline.

The window uses an app drawn title bar, so the minimise, maximise and hide controls are regular buttons and not native window controls. A screen reader announces them as buttons, and the native window menu is not available. The hide button sends the window to the tray. Quitting is done from the tray menu.

## <sub><img src="docs/icons/alert.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Known limitations

- **Pointer required for several controls.** The model, message style and settings dropdowns, the switches, the window controls, the copy button and the `RECENT COMMITS` header are drawn as pointer targets and are not in the tab order yet. A keyboard user can open the window, pick a folder, generate a message and edit it, but changing the model or a setting or opening the commit timeline needs a mouse or a touchpad.
- **Copy has no shortcut.** Select the message text and press `Ctrl+C`. The app shows the same hint when the clipboard call fails.
- **Quitting is pointer only.** The tray menu holds `Exit`, and the tray is opened with the pointer. There is no keyboard item for it in the window.
- **Menus ignore `Esc`.** An open dropdown closes when an item is chosen or when focus moves away, not with `Esc`.
- **One element in the tab order.** The message editor is the only focusable control today, so `Tab` has nothing else to move to.
- **Text size.** Font sizes are fixed pixels. Increasing the text size in the operating system does not enlarge the interface, because the app follows the display scale factor, not the text scale setting. Raising the display scale is the workaround, and it makes the whole window larger.
- **High contrast themes.** The app does not read the Windows high contrast theme and keeps its own dark palette. Body text on the window background is 13.6:1, muted secondary text is 4.83:1 and the teal accent is 10.05:1, but a forced system colour scheme is not supported.
- **Reduced motion on Windows.** The Linux build reads `org.freedesktop.appearance` from the desktop portal and turns transitions off when reduced motion is set. The Windows build does not read the system setting yet, so the short transitions stay on.
- **Wayland global shortcut.** The `Ctrl+Alt+G` shortcut is registered through the desktop portal. It only works when the app is started from its desktop entry, because a process started from a terminal has no desktop identity. The footer shows a note when the shortcut is unavailable, and the app remains usable from the window.
- **Screen reader testing.** There is no published test matrix for specific screen readers or versions yet. If a control is announced with the wrong name, state or position, that is a bug worth reporting.
- **No third party audit.** This page is not a certification. No external accessibility audit has been performed.

## <sub><img src="docs/icons/bug.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;Reporting a barrier

Open an [accessibility issue](https://github.com/Erogz/CommitQuill/issues/new?template=bug_report.yml&title=%5BA11y%5D%3A+) and start the description with what you use. Useful details:

- CommitQuill version from the footer, and how you installed it.
- Operating system, and Wayland or X11 on Linux.
- Screen reader, magnification or input tool and its version.
- What you expected to hear or see, and what happened instead.
- The steps that lead to the barrier.

Include no diff and no private repository content. If the report has to stay private, email the maintainer at [oguzeren.dev@gmail.com](mailto:oguzeren.dev@gmail.com).

## <sub><img src="docs/icons/target.png" width="24" height="24" alt="" align="top" /></sub>&nbsp;What we aim for

The target is WCAG 2.2 level AA where it applies to a desktop interface, plus the platform conventions of Windows and the common Linux desktops. When a requirement cannot be met, it is listed under known limitations instead of being left unsaid.
