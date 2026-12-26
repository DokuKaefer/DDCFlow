# Run in a shell with Rust, the matching Windows linker and Python 3 on PATH.
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
$rust = (& rustc --print sysroot)
if ($LASTEXITCODE -ne 0) { throw 'Rust fehlt.' }
$homeDir = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PWD 'target' }
$flags = @(
    "--remap-path-prefix=$PWD=/source",
    "--remap-path-prefix=$rust=/rust",
    "--remap-path-prefix=$env:USERPROFILE=/user",
    "--remap-path-prefix=$homeDir=/cargo",
    "--remap-path-prefix=$target=/build"
)
$previous = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    cargo fmt --check
    if ($LASTEXITCODE) { throw 'Formatierung prüfen.' }
    cargo test --locked --release
    if ($LASTEXITCODE) { throw 'Rust-Tests fehlgeschlagen.' }
    cargo clippy --locked --release --all-targets -- -D warnings
    if ($LASTEXITCODE) { throw 'Clippy fehlgeschlagen.' }
    $resources = Join-Path $target 'ddcflow-resources'
    py -3 scripts/resources.py $resources
    if ($LASTEXITCODE) { throw 'Windows-Ressourcen fehlgeschlagen.' }
    $resource = Join-Path $resources 'app.o'
    cargo rustc --locked --release --bin DDCFlow-Preview -- -C "link-arg=$resource"
    if ($LASTEXITCODE) { throw 'Build fehlgeschlagen.' }
    py -3 scripts/test_privacy.py
    if ($LASTEXITCODE) { throw 'Datenschutztests fehlgeschlagen.' }
    $exe = Join-Path $target 'release/DDCFlow-Preview.exe'
    py -3 scripts/privacy.py --package $exe
    if ($LASTEXITCODE) { throw 'EXE gesperrt.' }
    New-Item -ItemType Directory -Force -Path out | Out-Null
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "([0-9.]+)"$').Matches.Groups[1].Value
    if (-not $version) { throw 'Version fehlt.' }
    $outputExe = "out/DDCFlow-$version.exe"
    Copy-Item -LiteralPath $exe -Destination $outputExe
    if ((Get-FileHash $exe).Hash -ne (Get-FileHash $outputExe).Hash) {
        throw 'Kopie stimmt nicht überein.'
    }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previous
}
