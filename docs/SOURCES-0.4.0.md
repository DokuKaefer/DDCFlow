# DDCFlow 0.4.0 · Quellcode und Build-Anleitung

[Quellcode als ZIP](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.4.0.zip) · [Tag v0.4.0](https://github.com/DokuKaefer/DDCFlow/tree/v0.4.0) · [Downloads](https://github.com/DokuKaefer/DDCFlow/releases/tag/v0.4.0)

Der Tag verweist auf den Commit `83ae83d56578855049c3e2c1338ca85c222c2303`. Das Archiv enthält den Quellcode der App und des Stream-Deck-Moduls, die Ressourcen, die Build- und Installationsskripte sowie die [festgelegten Paketversionen](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/Cargo.lock). Die Tabelle unten verlinkt den Quellcode der für Windows verwendeten Cargo-Pakete. Die Prüfsummen beziehen sich auf die jeweiligen Quellarchive.

## Windows x64

Entpacke das Archiv und öffne PowerShell im Projektordner. Die folgenden Werkzeuge wurden für die Windows-Version verwendet.

- [Rust 1.100.1](https://github.com/rust-lang/rust/tree/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf) für `x86_64-pc-windows-gnu` als aktive Toolchain mit Cargo, rustfmt und Clippy
- [MinGW-w64 14.0.0](https://github.com/mingw-w64/mingw-w64/tree/v14.0.0) mit [GCC 16.2.0](https://gcc.gnu.org/releases.html) und `windres` im Suchpfad
- Python 3 mit dem Launcher `py`
- Für das Setup [NSIS 3.13](https://nsis.sourceforge.io/Download) mit `makensis` im Suchpfad oder über `DDCFLOW_NSIS`

```powershell
cargo fetch --locked --target x86_64-pc-windows-gnu
./scripts/build.ps1
py -3 scripts/package.py --setup
```

[Cargo](https://doc.rust-lang.org/cargo/commands/cargo-fetch.html) lädt die Quellen der Abhängigkeiten. Das Build-Skript prüft und kompiliert die App. Der letzte Schritt erzeugt beide ZIP-Dateien, das Setup und die Prüfsummen im Ordner `out`. Ohne `--setup` entfällt der NSIS-Schritt.

## Source and build instructions

Download and extract the [v0.4.0 source archive](https://github.com/DokuKaefer/DDCFlow/archive/refs/tags/v0.4.0.zip). It includes the app, Stream Deck module, resources, build scripts, installer sources and Cargo lockfile. Use the Windows x64 GNU toolchain listed above. Run the three commands in PowerShell from the extracted project directory. Cargo fetches the locked sources. The remaining commands test the app, build it and write the executable, both ZIP files, installer and checksums to `out`. Omit `--setup` to skip NSIS.

## Lizenzen · Licences

- [DDCFlow · GPL-3.0-only](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/LICENSE)
- [Cargo und GeoNames](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/licenses/Dependencies.md) · [Lucide](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/licenses/Lucide.txt) · [NSIS](https://github.com/DokuKaefer/DDCFlow/blob/v0.4.0/licenses/NSIS.txt)
- [Rust, MinGW-w64 und GCC · Runtime notices](../licenses/Runtime-0.4.0.txt) · [Weitere Hinweise · Other notices](https://github.com/DokuKaefer/DDCFlow/tree/v0.4.0/licenses)

## Cargo-Pakete · Windows dependency sources

| Quellarchiv · Source archive | SHA-256 |
| --- | --- |
| [bytes 1.12.2](https://static.crates.io/crates/bytes/bytes-1.12.2.crate) | `776dfebd015e2d8732c684a2c71003674ccb49457b539b9e82151ba38e96dd7c` |
| [cfg-if 1.0.5](https://static.crates.io/crates/cfg-if/cfg-if-1.0.5.crate) | `4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600` |
| [fastrand 2.5.0](https://static.crates.io/crates/fastrand/fastrand-2.5.0.crate) | `da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223` |
| [getrandom 0.4.4](https://static.crates.io/crates/getrandom/getrandom-0.4.4.crate) | `5f75376cdd048a779756122d303fbc591883b726d51683b0d6f681990d188f3f` |
| [itoa 1.0.19](https://static.crates.io/crates/itoa/itoa-1.0.19.crate) | `3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4` |
| [memchr 2.8.4](https://static.crates.io/crates/memchr/memchr-2.8.4.crate) | `4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36` |
| [mio 1.2.6](https://static.crates.io/crates/mio/mio-1.2.6.crate) | `2cdc282e00476816b4c0672d24e3cbf09caf9fef4916d8910fd9ffcefaebdc0b` |
| [once_cell 1.21.4](https://static.crates.io/crates/once_cell/once_cell-1.21.4.crate) | `9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50` |
| [pin-project-lite 0.2.19](https://static.crates.io/crates/pin-project-lite/pin-project-lite-0.2.19.crate) | `f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe` |
| [proc-macro2 1.0.107](https://static.crates.io/crates/proc-macro2/proc-macro2-1.0.107.crate) | `985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9` |
| [quick-xml 0.38.4](https://static.crates.io/crates/quick-xml/quick-xml-0.38.4.crate) | `b66c2058c55a409d601666cffe35f04333cf1013010882cec174a7467cd4e21c` |
| [quote 1.0.47](https://static.crates.io/crates/quote/quote-1.0.47.crate) | `1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001` |
| [serde 1.0.230](https://static.crates.io/crates/serde/serde-1.0.230.crate) | `8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9` |
| [serde_core 1.0.230](https://static.crates.io/crates/serde_core/serde_core-1.0.230.crate) | `10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28` |
| [serde_derive 1.0.230](https://static.crates.io/crates/serde_derive/serde_derive-1.0.230.crate) | `b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e` |
| [serde_json 1.0.157](https://static.crates.io/crates/serde_json/serde_json-1.0.157.crate) | `debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc` |
| [socket2 0.6.7](https://static.crates.io/crates/socket2/socket2-0.6.7.crate) | `6c82ecb6d3ec0fdcb95f7888314ae961077031c05fb6977ed0f27dab5433f17b` |
| [syn 2.0.119](https://static.crates.io/crates/syn/syn-2.0.119.crate) | `872831b642d1a07999a962a351ed35b955ea2cfc8f3862091e2a240a84f17297` |
| [syn 3.0.10](https://static.crates.io/crates/syn/syn-3.0.10.crate) | `4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79` |
| [tempfile 3.27.0](https://static.crates.io/crates/tempfile/tempfile-3.27.0.crate) | `32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd` |
| [tokio 1.55.0](https://static.crates.io/crates/tokio/tokio-1.55.0.crate) | `ecb21a858e7bdbe77dd1bc4a733743458aa1264d26f127ee7de297c57de2af1e` |
| [unicode-ident 1.0.27](https://static.crates.io/crates/unicode-ident/unicode-ident-1.0.27.crate) | `a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563` |
| [windows 0.62.2](https://static.crates.io/crates/windows/windows-0.62.2.crate) | `527fadee13e0c05939a6a05d5bd6eec6cd2e3dbd648b9f8e447c6518133d8580` |
| [windows-collections 0.3.2](https://static.crates.io/crates/windows-collections/windows-collections-0.3.2.crate) | `23b2d95af1a8a14a3c7367e1ed4fc9c20e0a26e79551b1454d72583c97cc6610` |
| [windows-core 0.62.2](https://static.crates.io/crates/windows-core/windows-core-0.62.2.crate) | `b8e83a14d34d0623b51dce9581199302a221863196a1dde71a7663a4c2be9deb` |
| [windows-future 0.3.2](https://static.crates.io/crates/windows-future/windows-future-0.3.2.crate) | `e1d6f90251fe18a279739e78025bd6ddc52a7e22f921070ccdc67dde84c605cb` |
| [windows-implement 0.60.2](https://static.crates.io/crates/windows-implement/windows-implement-0.60.2.crate) | `053e2e040ab57b9dc951b72c264860db7eb3b0200ba345b4e4c3b14f67855ddf` |
| [windows-interface 0.59.3](https://static.crates.io/crates/windows-interface/windows-interface-0.59.3.crate) | `3f316c4a2570ba26bbec722032c4099d8c8bc095efccdc15688708623367e358` |
| [windows-link 0.101.0](https://static.crates.io/crates/windows-link/windows-link-0.101.0.crate) | `f4e57b2aae53a240c62b65069a63eaf8d5fa747f5d0d8e670c5210a98847bce4` |
| [windows-link 0.2.1](https://static.crates.io/crates/windows-link/windows-link-0.2.1.crate) | `f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5` |
| [windows-numerics 0.3.1](https://static.crates.io/crates/windows-numerics/windows-numerics-0.3.1.crate) | `6e2e40844ac143cdb44aead537bbf727de9b044e107a0f1220392177d15b0f26` |
| [windows-result 0.4.1](https://static.crates.io/crates/windows-result/windows-result-0.4.1.crate) | `7781fa89eaf60850ac3d2da7af8e5242a5ea78d1a11c49bf2910bb5a73853eb5` |
| [windows-strings 0.5.1](https://static.crates.io/crates/windows-strings/windows-strings-0.5.1.crate) | `7837d08f69c77cf6b07689544538e017c1bfcf57e34b4c0ff58e6c2cd3b37091` |
| [windows-sys 0.61.2](https://static.crates.io/crates/windows-sys/windows-sys-0.61.2.crate) | `ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc` |
| [windows-threading 0.2.1](https://static.crates.io/crates/windows-threading/windows-threading-0.2.1.crate) | `3949bd5b99cafdf1c7ca86b43ca564028dfe27d66958f2470940f73d86d75b37` |
| [winreg 0.56.0](https://static.crates.io/crates/winreg/winreg-0.56.0.crate) | `7d6f32a0ff4a9f6f01231eb2059cc85479330739333e0e58cadf03b6af2cca10` |
| [zmij 1.0.23](https://static.crates.io/crates/zmij/zmij-1.0.23.crate) | `29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b` |
