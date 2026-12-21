# Milsi standard library (`std/`)

This folder holds placeholders for future modules of the Milsi standard library.

## Layout

- `std/io/` — input and output: terminal, files, data streams.
- `std/fs/` — file system: read, write, walk folders, paths.
- `std/net/` — network: HTTP requests, sockets, URLs.

## Status

The standard library is not implemented yet in the current version (Milsi 2026).
All built-in functionality lives in the `milsi::standard` crate (the `print` built-in and string formatting).

Modules in `std/` will be loaded through the `dependencies` section of `milsi.yaml` in future versions of the language.
