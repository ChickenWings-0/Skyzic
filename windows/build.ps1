# Builds the downloads for Windows into dist\: a portable zip, and the installer if Inno Setup 6 is available.
# Usage: windows\build.ps1 [-InnoSetup path\to\ISCC.exe]
param([string]$InnoSetup)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$project = Join-Path $PSScriptRoot 'Skyzic\Skyzic.csproj'
$dist = Join-Path $root 'dist'
$app = Join-Path $dist 'Skyzic'
$version = ([xml](Get-Content $project)).Project.PropertyGroup.Version | Where-Object { $_ } | Select-Object -First 1

if (Test-Path $app) { Remove-Item $app -Recurse -Force }
dotnet publish $project -c Release -r win-x64 --self-contained true -p:DebugType=none -o $app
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
Get-ChildItem $dist -File | ForEach-Object { '{0}  {1:n0} MB' -f $_.Name, ($_.Length / 1MB) }
