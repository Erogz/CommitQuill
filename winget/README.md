# <img src="../docs/icons/download.png" width="28" height="28" alt="" align="absmiddle" />&nbsp;winget package

The manifests under `Erogz/CommitQuill/<version>/` are ready to be copied into a
fork of [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) at the
same path.

## <img src="../docs/icons/package.png" width="22" height="22" alt="" align="absmiddle" />&nbsp;Why the portable build

`CommitQuill-<version>-setup.exe` is a custom installer and accepts no silent
switch, so the winget validation pipeline cannot install it unattended. The
portable executable is a single binary, which winget can place in its package
folder and expose as the `CommitQuill` command.

If silent install is wanted later, add a `/S` flag to `tools/installer` that
installs to the default folder without a window, then switch `InstallerType` to
`exe` and point `InstallerUrl` at the setup file.

## <img src="../docs/icons/pull-request.png" width="22" height="22" alt="" align="absmiddle" />&nbsp;Submitting

1. Attach the portable build to the release:
   `gh release upload v<version> dist/CommitQuill-<version>.exe`
2. Check the hash in the installer manifest matches:
   `(Get-FileHash dist/CommitQuill-<version>.exe -Algorithm SHA256).Hash`
3. Validate locally: `winget validate --manifest winget/Erogz/CommitQuill/<version>`
4. Fork `microsoft/winget-pkgs`, copy the folder, commit, open a pull request.
5. Wait for the validation pipeline and a moderator merge, then
   `winget install Erogz.CommitQuill` works.

## <img src="../docs/icons/tag.png" width="22" height="22" alt="" align="absmiddle" />&nbsp;New version

winget-pkgs takes one pull request per version. For each release:

1. `wingetcreate update Erogz.CommitQuill -u https://github.com/Erogz/CommitQuill/releases/download/v<version>/CommitQuill-<version>.exe -v <version> --submit`
2. Or copy the previous folder, change `PackageVersion`, `InstallerUrl`,
   `InstallerSha256` and `ReleaseNotesUrl`.

The Microsoft Store listing does this work automatically now that the MSIX build
is in the Store, so this folder is the fallback path.
