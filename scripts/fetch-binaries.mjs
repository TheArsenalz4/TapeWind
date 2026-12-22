// Downloads yt-dlp, Deno and FFmpeg into src-tauri/binaries.
// Every version is pinned with its SHA-256, so a changed or damaged file is rejected.
import { execFile } from 'node:child_process'
import { createHash } from 'node:crypto'
import { createReadStream, createWriteStream } from 'node:fs'
import { chmod, copyFile, mkdir, readFile, readdir, rename, rm, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { Readable } from 'node:stream'
import { pipeline } from 'node:stream/promises'
import tls from 'node:tls'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { promisify } from 'node:util'

const run = promisify(execFile)
const OUT_DIR = fileURLToPath(new URL('../src-tauri/binaries/', import.meta.url))
const GITHUB = 'https://github.com'
const FFMPEG_MAC = 'https://ffmpeg.martin-riedl.de/download/macos/arm64/1795207104_9.1'

// files: which files of the zip to keep, and where to put them. With keepFolders they stay in
// their folders, instead of all together.
// To update a tool, change its url and sha256 together, using the checksum its authors publish.
const SOURCES = {
  'win32-x64': [
    {
      name: 'yt-dlp',
      version: '2026.12.12',
      url: `${GITHUB}/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp.exe`,
      sha256: '4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6',
      saveAs: 'yt-dlp.exe',
    },
    {
      name: 'Deno',
      version: '2.9.10',
      url: `${GITHUB}/denoland/deno/releases/download/v2.9.10/deno-x86_64-pc-windows-msvc.zip`,
      sha256: 'a450f28de01bcad49005eb4a1963883e871c19a0a1f642292882e5d079f3482d',
      files: [{ match: /^deno\.exe$/, to: '' }],
    },
    {
      // Month-end build: daily builds are deleted after a while. "shared" is less than half
      // the size because ffmpeg and ffprobe use the same DLLs, which must stay next to them.
      name: 'FFmpeg',
      version: 'N-129398-gbfce5ca571',
      url: `${GITHUB}/yt-dlp/FFmpeg-Builds/releases/download/autobuild-2026-11-29-21-54/ffmpeg-N-129398-gbfce5ca571-win64-gpl-shared.zip`,
      sha256: 'd04429f088fda91fcd5f21753425e26f100a6a10f13d025dc6c0eee8f8b16e1b',
      files: [
        { match: /^[^/]+\/bin\/(ffmpeg\.exe|ffprobe\.exe|[^/]+\.dll)$/, to: 'ffmpeg' },
        { match: /^[^/]+\/LICENSE(\.txt)?$/, to: 'ffmpeg' },
      ],
    },
  ],
  'darwin-arm64': [
    {
      // In a folder and not as a single file, which takes 10 seconds to start each time
      name: 'yt-dlp',
      version: '2026.12.12',
      url: `${GITHUB}/yt-dlp/yt-dlp/releases/download/2026.12.12/yt-dlp_macos.zip`,
      sha256: '29148ce37b511c90c7df1972b0c42746b20eef22dfc307224a1364ca3b5e1991',
      files: [{ match: /^(yt-dlp_macos$|_internal\/)/, to: 'yt-dlp', keepFolders: true }],
    },
    {
      name: 'Deno',
      version: '2.9.10',
      url: `${GITHUB}/denoland/deno/releases/download/v2.9.10/deno-aarch64-apple-darwin.zip`,
      sha256: 'ca251cc3a3e5372d6e3e45fe897f618b85b810996d23397d5c07c2581e7d0b85',
      files: [{ match: /^deno$/, to: '' }],
    },
    // FFmpeg does not publish programs for Mac, and the builds of yt-dlp do not include it.
    // These are signed by their author with an Apple certificate, and work since macOS 12.
    {
      name: 'FFmpeg',
      version: '9.1',
      url: `${FFMPEG_MAC}/ffmpeg.zip`,
      sha256: '1f66e9a690a7f1c9e60b012379f8869c11818d1797f45b21dbb2f2564ba61ae1',
      files: [{ match: /^ffmpeg$/, to: 'ffmpeg' }],
    },
    {
      name: 'FFprobe',
      version: '9.1',
      url: `${FFMPEG_MAC}/ffprobe.zip`,
      sha256: '6ef2df5f575042923a28537ab37adf936f28bf3e7b85de23a1447ed447ec1dbd',
      files: [{ match: /^ffprobe$/, to: 'ffmpeg' }],
    },
  ],
}

export async function sha256(file) {
  const hash = createHash('sha256')
  await pipeline(createReadStream(file), hash)
  return hash.digest('hex')
}

/** Downloads url to dest. dest only exists afterwards if the checksum matched. */
export async function download(url, expected, dest) {
  const partial = `${dest}.part`
  try {
    const res = await fetch(url)
    if (!res.ok) throw new Error(`el servidor respondió ${res.status}`)
    await pipeline(Readable.fromWeb(res.body), createWriteStream(partial))
    const actual = await sha256(partial)
    if (actual !== expected) {
      throw new Error(`la huella SHA-256 no coincide\n  esperada: ${expected}\n  recibida: ${actual}`)
    }
    await rename(partial, dest)
  } finally {
    await rm(partial, { force: true })
  }
}

/** True if every file recorded for this source is still there and unchanged. */
export async function isInstalled(source, record, outDir) {
  if (record?.sha256 !== source.sha256) return false
  for (const [file, hash] of Object.entries(record.files)) {
    const actual = await sha256(path.join(outDir, file)).catch(() => null)
    if (actual !== hash) return false
  }
  return true
}

async function unzip(archive, dir) {
  // Windows and macOS both ship bsdtar, which reads zip files. Use the system one,
  // because Git Bash adds a different tar that does not. Relative paths avoid
  // trouble with accents in the project path.
  const tar =
    process.platform === 'win32'
      ? path.join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe')
      : '/usr/bin/tar'
  await mkdir(dir)
  await run(tar, ['-xf', path.relative(dir, archive)], { cwd: dir })
}

async function install(source, outDir, tmpDir) {
  const work = path.join(tmpDir, source.name)
  await mkdir(work)
  const downloaded = path.join(work, source.saveAs ?? 'archive.zip')
  await download(source.url, source.sha256, downloaded)

  const copies = []
  if (source.saveAs) {
    copies.push([downloaded, source.saveAs])
  } else {
    const root = path.join(work, 'files')
    await unzip(downloaded, root)
    const entries = (await readdir(root, { recursive: true, withFileTypes: true }))
      .filter((entry) => !entry.isDirectory())
      .map((entry) => path.relative(root, path.join(entry.parentPath, entry.name)))
    for (const rule of source.files) {
      const found = entries.filter((entry) => rule.match.test(entry.replaceAll('\\', '/')))
      if (!found.length) throw new Error(`el archivo descargado no trae lo esperado (${rule.match})`)
      for (const entry of found) {
        copies.push([path.join(root, entry), path.join(rule.to, rule.keepFolders ? entry : path.basename(entry))])
      }
    }
  }

  const files = {}
  for (const [from, to] of copies) {
    const dest = path.join(outDir, to)
    await mkdir(path.dirname(dest), { recursive: true })
    await copyFile(from, dest)
    await chmod(dest, 0o755)
    files[to.replaceAll('\\', '/')] = await sha256(dest)
  }
  return { version: source.version, sha256: source.sha256, files }
}

export async function installAll(sources, outDir, log = console.log) {
  const recordFile = path.join(outDir, 'installed.json')
  const tmpDir = path.join(outDir, '.download')
  const records = await readFile(recordFile, 'utf8').then(JSON.parse).catch(() => ({}))
  await rm(tmpDir, { recursive: true, force: true })
  await mkdir(tmpDir, { recursive: true })
  try {
    const results = await Promise.allSettled(
      sources.map(async (source) => {
        const label = `${source.name} ${source.version}`
        if (await isInstalled(source, records[source.name], outDir)) {
          log(`${label}: ya estaba y es correcto`)
          return
        }
        log(`${label}: descargando`)
        try {
          records[source.name] = await install(source, outDir, tmpDir)
        } catch (error) {
          throw new Error(`${label}: ${error.cause?.message ?? error.message}`)
        }
        log(`${label}: listo y verificado`)
      }),
    )
    await writeFile(recordFile, JSON.stringify(records, null, 2) + '\n')
    const errors = results.filter((r) => r.status === 'rejected').map((r) => r.reason.message)
    if (errors.length) throw new Error(errors.join('\n'))
  } finally {
    await rm(tmpDir, { recursive: true, force: true })
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  // Also trust the certificates of the system, for PCs where an antivirus inspects HTTPS
  tls.setDefaultCACertificates([...tls.getCACertificates('default'), ...tls.getCACertificates('system')])
  const platform = `${process.platform}-${process.arch}`
  try {
    if (!SOURCES[platform]) throw new Error(`Todavía no hay ejecutables definidos para ${platform}`)
    await installAll(SOURCES[platform], OUT_DIR)
  } catch (error) {
    console.error(`\nNo se pudo completar:\n${error.message}`)
    process.exitCode = 1
  }
}
