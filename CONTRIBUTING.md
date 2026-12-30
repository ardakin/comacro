# Contributing

Open an issue before large changes. Turkish and English are both fine.

## Layout

- `crates/core`: pure logic (drift, macro engine, profiles)
- `crates/platform`: SDL3, ViGEm, HidHide
- `src-tauri`: desktop shell
- `src`: Svelte interface

## Before a pull request

```powershell
npm test
```

```powershell
npm run check
```

```powershell
cargo test --workspace
```

Add a test for behaviour changes. Say which physical controllers you tried.
