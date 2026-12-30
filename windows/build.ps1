# Builds the downloads for Windows into dist\: a portable zip, and the installer if Inno Setup 6 is available.
# Usage: windows\build.ps1 [-InnoSetup path\to\ISCC.exe] [-Store]
# -Store also makes the Microsoft Store package. Fill in windows\store\identity.json from Partner Center first.
param([string]$InnoSetup, [switch]$Store)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$project = Join-Path $PSScriptRoot 'Skyzic\Skyzic.csproj'
$dist = Join-Path $root 'dist'
$app = Join-Path $dist 'Skyzic'
$version = ([xml](Get-Content $project)).Project.PropertyGroup.Version | Where-Object { $_ } | Select-Object -First 1

# The terminal show is written in Rust: https://rustup.rs
$terminal = Join-Path $root 'terminal'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Rust was not found. It builds the terminal show. Get it from https://rustup.rs' }
# From inside its folder, so its own .cargo\config.toml counts.
Push-Location $terminal
cargo build --release --locked --target-dir (Join-Path $terminal 'target')
Pop-Location
if ($LASTEXITCODE) { throw 'The terminal show could not be built.' }

if (Test-Path $app) { Remove-Item $app -Recurse -Force }
dotnet publish $project -c Release -r win-x64 --self-contained true -p:DebugType=none "-p:TerminalShow=$terminal\target\release\beatscope.exe" -o $app
if ($LASTEXITCODE) { throw 'The build failed.' }

$zip = Join-Path $dist "Skyzic-$version-x64-portable.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive $app $zip -CompressionLevel Fastest

if (-not $InnoSetup) {
    $InnoSetup = @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe") |
        Where-Object { Test-Path $_ } | Select-Object -First 1
}
if ($InnoSetup) {
    & $InnoSetup /Qp "/DVersion=$version" "/DSource=$app" "/O$dist" (Join-Path $PSScriptRoot 'installer\Skyzic.iss')
    if ($LASTEXITCODE) { throw 'The installer could not be made.' }
} else {
    Write-Warning 'Inno Setup 6 was not found, so no installer was made.'
}
if ($Store) {
    $source = Join-Path $PSScriptRoot 'store'
    $identity = Get-Content (Join-Path $source 'identity.json') -Raw | ConvertFrom-Json
    if (-not ($identity.Name -and $identity.Publisher -and $identity.PublisherDisplayName)) { throw 'Fill in windows\store\identity.json first. The values are in Partner Center, under Product identity.' }
    # Microsoft's packaging tools, from NuGet.
    $tools = Join-Path $dist 'sdk'
    if (-not (Test-Path "$tools\makeappx.exe")) {
        New-Item -ItemType Directory -Force $tools | Out-Null
        $sdk = '10.0.28000.3231'
        Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.windows.sdk.buildtools/$sdk/microsoft.windows.sdk.buildtools.$sdk.nupkg" -OutFile "$tools\sdk.zip" -UseBasicParsing
        Expand-Archive "$tools\sdk.zip" "$tools\all" -Force
        Copy-Item "$tools\all\bin\*\x64\*" $tools -Recurse -Force
        Remove-Item "$tools\all", "$tools\sdk.zip" -Recurse -Force
    }
    $package = Join-Path $dist 'store'
    if (Test-Path $package) { Remove-Item $package -Recurse -Force }
    Copy-Item $app $package -Recurse
    Copy-Item (Join-Path $source 'images') $package -Recurse
    # The Store doesn't accept versions that start with 0, so 0.1.0 becomes 1.1.0.0 there.
    $v = [version]$version
    $text = (Get-Content (Join-Path $source 'AppxManifest.xml') -Raw).Replace('{Version}', "$($v.Major + 1).$($v.Minor).$($v.Build).0")
    foreach ($word in 'Name', 'Publisher', 'PublisherDisplayName') { $text = $text.Replace("{$word}", [Security.SecurityElement]::Escape($identity.$word)) }
    [IO.File]::WriteAllText("$package\AppxManifest.xml", $text)
    & "$tools\makepri.exe" createconfig /cf "$dist\priconfig.xml" /dq en-US /o | Out-Null
    & "$tools\makepri.exe" new /pr $package /cf "$dist\priconfig.xml" /mn "$package\AppxManifest.xml" /of "$package\resources.pri" /o | Out-Null
    if ($LASTEXITCODE) { throw 'The pictures could not be indexed.' }
    Remove-Item "$dist\priconfig.xml"
    & "$tools\makeappx.exe" pack /d $package /p (Join-Path $dist "Skyzic-$version-x64.msix") /o | Select-Object -Last 2
    if ($LASTEXITCODE) { throw 'The Store package could not be made.' }
}
Get-ChildItem $dist -File | ForEach-Object { '{0}  {1:n0} MB' -f $_.Name, ($_.Length / 1MB) }
