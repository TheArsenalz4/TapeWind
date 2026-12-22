import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { after, before, beforeEach, test } from 'node:test'
import { installAll } from './fetch-binaries.mjs'

const CONTENT = 'fake tool'
const HASH = createHash('sha256').update(CONTENT).digest('hex')
let server, base, dir, hits, zip

before(async () => {
  server = createServer((req, res) => {
    hits++
    if (req.url === '/tool') return res.end(CONTENT)
    if (req.url === '/zip') return res.end(zip)
    res.writeHead(404).end('not found')
  })
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve))
  base = `http://127.0.0.1:${server.address().port}`
})
after(() => server.close())
beforeEach(async (t) => {
  hits = 0
  dir = await mkdtemp(path.join(tmpdir(), 'tapewind-ñ-'))
  t.after?.(() => rm(dir, { recursive: true, force: true }))
})

const tool = (extra) => ({ name: 'tool', version: '1', url: `${base}/tool`, sha256: HASH, saveAs: 'tool.exe', ...extra })
const install = (...sources) => installAll(sources, dir, () => {})

test('saves a file whose checksum matches', async () => {
  await install(tool())
  assert.equal(await readFile(path.join(dir, 'tool.exe'), 'utf8'), CONTENT)
  assert.deepEqual((await readdir(dir)).sort(), ['installed.json', 'tool.exe'])
})

test('rejects a wrong checksum and leaves no file behind', async () => {
  await assert.rejects(install(tool({ sha256: '0'.repeat(64) })), /SHA-256 no coincide/)
  assert.deepEqual(await readdir(dir), ['installed.json'])
})

test('reports a server error', async () => {
  await assert.rejects(install(tool({ url: `${base}/missing` })), /respondió 404/)
})

test('does not download again when the file is correct', async () => {
  await install(tool())
  await install(tool())
  assert.equal(hits, 1)
})

test('downloads again when the file was modified or removed', async () => {
  await install(tool())
  await writeFile(path.join(dir, 'tool.exe'), 'changed')
  await install(tool())
  assert.equal(await readFile(path.join(dir, 'tool.exe'), 'utf8'), CONTENT)
  await rm(path.join(dir, 'tool.exe'))
  await install(tool())
  assert.equal(hits, 3)
})

test('one failure does not stop the others', async () => {
  await assert.rejects(install(tool({ name: 'bad', url: `${base}/missing`, saveAs: 'bad.exe' }), tool()), /bad 1/)
  assert.equal(await readFile(path.join(dir, 'tool.exe'), 'utf8'), CONTENT)
})

// The system tar can write zip files on Windows and macOS, but not on Linux
test('keeps the folders of a zip only when asked', { skip: process.platform === 'linux' }, async () => {
  const source = path.join(dir, 'source')
  await mkdir(path.join(source, 'lib', 'deep'), { recursive: true })
  await writeFile(path.join(source, 'app'), 'app')
  await writeFile(path.join(source, 'lib', 'deep', 'part'), 'part')
  const tar = process.platform === 'win32' ? path.join(process.env.SystemRoot, 'System32', 'tar.exe') : '/usr/bin/tar'
  execFileSync(tar, ['--format', 'zip', '-cf', '../made.zip', 'app', 'lib'], { cwd: source })
  zip = await readFile(path.join(dir, 'made.zip'))
  const packed = {
    name: 'packed',
    version: '1',
    url: `${base}/zip`,
    sha256: createHash('sha256').update(zip).digest('hex'),
    files: [
      { match: /^(app$|lib\/)/, to: 'whole', keepFolders: true },
      { match: /part$/, to: 'flat' },
    ],
  }
  await install(packed)
  assert.equal(await readFile(path.join(dir, 'whole', 'app'), 'utf8'), 'app')
  assert.equal(await readFile(path.join(dir, 'whole', 'lib', 'deep', 'part'), 'utf8'), 'part')
  assert.equal(await readFile(path.join(dir, 'flat', 'part'), 'utf8'), 'part')
})
