// Collects the license texts of the libraries inside the app, for the installer.
// Most of them require their text to travel with the program.
import { execFileSync } from 'node:child_process'
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('..', import.meta.url))
const out = path.join(root, 'src-tauri', 'target', 'THIRD_PARTY_LICENSES.txt')
const NPM = ['svelte', '@tauri-apps/api', '@fontsource/familjen-grotesk']

const metadata = JSON.parse(
  execFileSync('cargo', ['metadata', '--format-version', '1', '--locked'], {
    cwd: path.join(root, 'src-tauri'),
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
  }),
)
const packages = [
  // Packages without a source are ours
  ...metadata.packages
    .filter((p) => p.source)
    .map((p) => ({ name: p.name, version: p.version, license: p.license, url: p.repository, dir: path.dirname(p.manifest_path) })),
  ...NPM.map((name) => {
    const dir = path.join(root, 'node_modules', name)
    const p = JSON.parse(readFileSync(path.join(dir, 'package.json'), 'utf8'))
    return { name, version: p.version, license: p.license, url: p.repository?.url ?? p.repository ?? p.homepage, dir }
  }),
].sort((a, b) => a.name.localeCompare(b.name))

// Many packages share the same text, so each one is written once
const texts = new Map()
const missing = []
for (const p of packages) {
  const files = readdirSync(p.dir).filter((file) => /^(licen[cs]e|copying|notice|unlicense)/i.test(file) && !/\.(rs|html)$/i.test(file))
  let found = false
  for (const file of files) {
    let text
    try {
      text = readFileSync(path.join(p.dir, file), 'utf8').replaceAll('\r\n', '\n').trim()
    } catch {
      continue // a folder
    }
    texts.set(text, [...(texts.get(text) ?? []), `${p.name} ${p.version}`])
    found = true
  }
  if (!found) missing.push(p)
}

const line = '='.repeat(80)
const list = (items) => items.map((p) => `${p.name} ${p.version}  ${p.license ?? 'see its page'}  ${p.url ?? ''}`).join('\n')
mkdirSync(path.dirname(out), { recursive: true })
writeFileSync(
  out,
  [
    'Libraries used by Tapewind, and their licenses.',
    'The programs in the "binaries" folder are described in THIRD_PARTY_NOTICES.md.',
    line,
    list(packages),
    ...(missing.length ? [line, 'These do not include a license file. Their license is the one named here:', list(missing)] : []),
    ...[...texts].flatMap(([text, names]) => [line, [...new Set(names)].join(', '), '', text]),
  ].join('\n\n') + '\n',
)
console.log(`${packages.length} libraries, ${texts.size} different texts, ${missing.length} without a license file`)
