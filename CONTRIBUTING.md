# Contributing to FUT13Enhanced

Thanks for taking an interest. Please read this and
[`CODE_STANDARDS.md`](CODE_STANDARDS.md) before opening a pull request.

## Ground rules

- **Never attach or commit EA's files**, a memory dump, a crash dump, or any
  crack or DRM component. Issues and pull requests that include them will be
  removed.
- **Check logs before posting them.** Server logs can contain your friends'
  names. Remove anything personal.
- **Verify in the game before calling something done.** "Built, not tested in
  game" is a fine and honest state; say it plainly.
- **Open an issue first** for anything larger than a small, obvious fix,
  especially a new hook in the loader or a change of architecture.

## Building and testing

Server (the tests run without the game):

```powershell
cd server\blaze
cargo test --release
```

Loader (the DLL, server included; needs rustup's `cargo` on PATH):

```powershell
.\loader\build.cmd
cd loader\build
.\test.exe "C:\path\to\FIFA 13\Game\data\loc\locale.big"
```

The loader test needs your own game's `locale.big`, which it only reads, and
ports 80, 10041 and 42127 free. It keeps the server's files in
`loader\build\test-home`, away from your club.

## Commits and patch notes

- Commit messages start with `feat:`, `fix:`, `docs:`, `chore:`, `refactor:` or
  `test:`.
- Every change a user would notice gets a `PATCHNOTES.md` entry in the same
  commit, including documentation corrections.

## AI assistance

This project is developed with heavy AI-assistant use, and that is fine in
contributions too. Confidently described output that was never verified is not.
