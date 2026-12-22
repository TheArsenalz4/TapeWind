# Contributing

Thank you for your interest in Tapewind. You can write in English or Spanish.

## Report a problem

[Open an issue](https://github.com/TheArsenalz4/TapeWind/issues/new/choose) and say what you did, what you expected and what happened. If the app shows **See details**, copy that text. Do not include links to private videos.

For a security problem, follow [SECURITY.md](SECURITY.md) instead.

## Change the code

For anything bigger than a small fix, open an issue first, so we can agree on the idea before you spend time on it.

1. Prepare the project as the [README](README.md#build-from-source) explains.
2. Create a branch from `main`: `feat/...`, `fix/...`, `docs/...` or `chore/...`.
3. Make small commits, one idea each, and run the checks.
4. Open a pull request about one topic.

### Commits

They follow [Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`, in English, in the imperative and with no final period.

- Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`
- Scopes: `engine` (Rust and yt-dlp), `ui` (Svelte), `app` (Tauri), `scripts`

```
feat(engine): validate YouTube links
fix(ui): keep focus after cancelling
```

Pull requests are merged with rebase, so every commit has to work on its own.

### Checks

| Command | Where | What it does |
|---|---|---|
| `npm run check` | root | Check the types of the interface |
| `npm test` | root | Test the scripts and the interface logic |
| `cargo test -p tapewind-engine` | `src-tauri` | Test the engine |
| `cargo clippy --workspace --all-targets -- -D warnings` | `src-tauri` | Lint the Rust code |
| `cargo fmt --all --check` | `src-tauri` | Check the format of the Rust code |

### Other commands

| Command | Where | What it does |
|---|---|---|
| `npm run tauri dev` | root | Run the app and reload it as you edit |
| `npm run tauri build -- --debug --no-bundle` | root | Build the app without an installer |
| `npm run installer` | root | Build the installer in `src-tauri/target/release/bundle`: `nsis` on Windows, `dmg` on Mac |
| `cargo run -p tapewind-engine --example analyze -- LINK` | `src-tauri` | Show the qualities of a video |
| `cargo run -p tapewind-engine --example download -- LINK 1080 FOLDER` | `src-tauri` | Download without the window. Use `mp3` or `m4a` for audio |

If npm fails with a certificate error because an antivirus inspects HTTPS, set `NODE_USE_SYSTEM_CA=1`. Do not turn off certificate verification.

## How the code is organized

| Folder | What it has |
|---|---|
| `src` | The interface, in Svelte. All the texts are in `src/lib/text.ts`, in both languages |
| `src-tauri/src` | The window and the commands the interface can call |
| `src-tauri/engine` | The engine: checks links, runs yt-dlp and reads its answers. It does not depend on Tauri, so it is quick to test |
| `scripts` | Downloads of the external programs and license collection |

Some rules keep the app safe and simple:

- The interface never runs programs and never sends paths or options. It only calls the Rust commands.
- A link is not trusted. Rust checks it and passes it as a separate argument, after `--`.
- Cancelling stops the whole process tree and deletes only the temp folder of that download.
- No component libraries. The design is our own.
- New texts go in both languages.

## License

By contributing, you agree that your work is published under the [GPL-3.0](LICENSE).
