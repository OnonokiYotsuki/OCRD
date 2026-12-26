# Builds the release version and puts it into dist\ocrd-<version>-x64.zip, and the source
# code of the last commit into dist\ocrd-<version>-src.zip.
#   powershell -ExecutionPolicy Bypass -File tools\package.ps1 [-Jobs 1] [-SkipBuild]
param([int]$Jobs = 0, [switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    if (-not $SkipBuild) {
        $build = @('build', '--release', '--workspace')
        if ($Jobs) { $build += '-j', $Jobs }
        cargo @build
        if ($LASTEXITCODE) { throw 'The build failed.' }
    }
    $meta = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $version = ($meta.packages | Where-Object name -eq 'ocrd-ui').version
    $bin = Join-Path $meta.target_directory 'release'
    $name = "ocrd-$version-x64"
    $stage = Join-Path $root "dist\$name"
    New-Item -ItemType Directory -Force $stage | Out-Null
    foreach ($f in "$bin\ocrd.exe", "$bin\ocrd-ui.exe", "$bin\ocrd-ocr.exe", 'LICENSE', 'THIRD-PARTY.md', 'README.md') { Copy-Item $f $stage -Force }
    Copy-Item 'models', 'docs' $stage -Recurse -Force
    # The guide points to manifests of services that come with ocrd.
    Copy-Item 'providers' $stage -Recurse -Force
    # The picture in the read-me.
    New-Item -ItemType Directory -Force "$stage\assets" | Out-Null
    Copy-Item 'assets\ocrd.png', 'assets\ocrd.svg' "$stage\assets" -Force
    $zip = "$stage.zip"
    # Compress-Archive writes backslashes, which not every program can unpack.
    & "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C (Split-Path $stage) $name
    if ($LASTEXITCODE) { throw 'The package failed.' }
    $made = @($zip)
    # A copy of the source code that was unpacked from an archive has no history to take it from.
    if (Test-Path '.git') {
        if (git status --porcelain) { Write-Warning 'Changes that are not committed are missing in the source package.' }
        $source = Join-Path $root "dist\ocrd-$version-src.zip"
        git archive --format=zip -9 "--prefix=ocrd-$version/" -o $source HEAD
        if ($LASTEXITCODE) { throw 'The source package failed.' }
        $made += $source
    }
    foreach ($z in $made) { '{0}  {1:N0} KB  SHA-256 {2}' -f $z, ((Get-Item $z).Length / 1KB), (Get-FileHash $z).Hash }
} finally { Pop-Location }
