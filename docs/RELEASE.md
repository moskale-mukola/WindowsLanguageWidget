# Releasing

## How updates reach users

1. You push a tag `vX.Y.Z`. `.github/workflows/build.yml` runs the tests, builds the NSIS
   installer, **signs** it with the updater key, and uploads `…-setup.exe`, `…-setup.exe.sig`
   and `latest.json` to the GitHub release. The release body is the `## [X.Y.Z]` section of
   `CHANGELOG.md`.
2. Installed apps fetch
   `https://github.com/moskale-mukola/WindowsLanguageWidget/releases/latest/download/latest.json`
   on start and every 6 hours. They check the signature with the public key in
   `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`), show the notes, and then either install
   right away (when auto-update is on and the layout is not locked) or wait for "Install now".
3. After the restart, the new version shows "Updated to vX.Y.Z" with the same notes.

Versions released before the updater existed (≤ 1.2.0) can't update themselves. Install the first
updater-enabled release by hand once. From then on, updates are automatic.

## One-time setup: the signing key

The updater only installs files signed with your private key. This is separate from Windows
code signing (SmartScreen). If you lose the key, installed copies can no longer auto-update,
and users must reinstall by hand once.

```powershell
npm install
npx tauri signer generate -w "$env:USERPROFILE\.tauri\windowslanguagewidget.key"
```

It asks for a password (recommended). It creates `windowslanguagewidget.key` (**private: never
commit it or share it, and back it up**) and `windowslanguagewidget.key.pub`.

1. Copy the whole contents of `windowslanguagewidget.key.pub` into `plugins.updater.pubkey`
   in `src-tauri/tauri.conf.json` (replacing the `REPLACE_WITH_...` placeholder) and commit it.
   The release workflow refuses to run while the placeholder is there.
2. Add two repository secrets (GitHub → Settings → Secrets and variables → Actions):
   `TAURI_SIGNING_PRIVATE_KEY` (the contents of the `.key` file) and
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. With the GitHub CLI:

   ```powershell
   Get-Content "$env:USERPROFILE\.tauri\windowslanguagewidget.key" -Raw | gh secret set TAURI_SIGNING_PRIVATE_KEY
   gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
   ```

A local `npm run build` needs the same two values as environment variables, because
`createUpdaterArtifacts` is on. `npm run dev` and the tests don't.

## Each release

1. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD` and add a new empty
   `## [Unreleased]` above it. Users see this text in the app, so write it for them.
2. Set the version `X.Y.Z` in `package.json`, `src-tauri/Cargo.toml` and
   `src-tauri/tauri.conf.json` (a test checks that they match). Run `npm test`.
3. Commit, push `master`, then push the tag:

   ```powershell
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

The workflow fails early if the tag doesn't match the version, the changelog section is
missing, or the signing key isn't configured.
