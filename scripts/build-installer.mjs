// Builds the installer. Rust writes the paths of the source files inside the program, and
// they include the name of whoever compiles it, so they are replaced with neutral ones.
import { spawnSync } from 'node:child_process'
import { rmSync } from 'node:fs'
import { homedir } from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.dirname(path.dirname(fileURLToPath(import.meta.url)))
const cargo = process.env.CARGO_HOME ?? path.join(homedir(), '.cargo')
const rustup = process.env.RUSTUP_HOME ?? path.join(homedir(), '.rustup')

const flags = [
  // The last match wins, so the most general goes first
  [homedir(), 'home'],
  [rustup, 'rustup'],
  [cargo, 'cargo'],
  [root, 'tapewind'],
].map(([from, to]) => `--remap-path-prefix=${from}=${to}`)

const run = (args) => {
  const { status } = spawnSync(process.execPath, args, {
    cwd: root,
    stdio: 'inherit',
    // This variable accepts paths with spaces, RUSTFLAGS does not
    env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f') },
  })
  if (status !== 0) process.exit(status ?? 1)
}

// Tauri copies the bundled files here. Some antivirus programs do not let a new program
// overwrite files in the Documents folder, but they let it create them
for (const copy of ['binaries', 'LICENSE.txt', 'THIRD_PARTY_NOTICES.md', 'THIRD_PARTY_LICENSES.txt']) {
  rmSync(path.join(root, 'src-tauri', 'target', 'release', copy), { recursive: true, force: true })
}

run(['scripts/third-party-licenses.mjs'])
// The second file only changes what is different on Mac
const configs = ['src-tauri/tauri.installer.conf.json']
if (process.platform === 'darwin') configs.push('src-tauri/tauri.installer.macos.conf.json')
run(['node_modules/@tauri-apps/cli/tauri.js', 'build', ...configs.flatMap((file) => ['--config', file])])
