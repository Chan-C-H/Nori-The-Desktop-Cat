# Builds Nori's Microsoft Store package.
#   1. Fill in store\identity.json with the values from Partner Center (Product identity page).
#   2. Build nori.exe for each processor type:  npx tauri build --no-bundle --target <target>
#   3. Run:  powershell -ExecutionPolicy Bypass -File store\make-msix.ps1
# Output in store\out\:
#   Nori_<version>.msixbundle         -> upload this to Partner Center (unsigned; Microsoft signs it)
#   test\Nori_<version>_x64_test.msix -> optional: self-signed copy for trying it on your own PC
#   test\NoriTest.cer                  -> trust this first (see the README) to install the test copy
param([string]$Root = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'
$store = Join-Path $Root 'store'
$id = Get-Content (Join-Path $store 'identity.json') -Raw | ConvertFrom-Json
$ver = (Get-Content (Join-Path $Root 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json).version
$msixVer = "$ver.0"                          # MSIX needs four numbers; the Store wants the last one to be 0

$kit = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" | Sort-Object FullName | Select-Object -Last 1
if (-not $kit) { throw 'makeappx.exe not found: install the Windows 10/11 SDK' }
$makeappx = $kit.FullName
$signtool = Join-Path $kit.DirectoryName 'signtool.exe'

$out = Join-Path $store 'out'; Remove-Item $out -Recurse -Force -ErrorAction SilentlyContinue
$bundleDir = Join-Path $out 'bundle'; New-Item -ItemType Directory -Force $bundleDir | Out-Null
$template = Get-Content (Join-Path $store 'AppxManifest.template.xml') -Raw

$targets = @{ 'x64' = 'x86_64-pc-windows-msvc'; 'arm64' = 'aarch64-pc-windows-msvc' }
foreach ($arch in $targets.Keys) {
  $exe = Join-Path $Root "src-tauri\target\$($targets[$arch])\release\nori.exe"
  if (-not (Test-Path $exe)) { Write-Host "skip $arch (no $exe)"; continue }
  $stage = Join-Path $out "stage-$arch"
  New-Item -ItemType Directory -Force $stage | Out-Null
  Copy-Item $exe $stage
  Copy-Item (Join-Path $store 'Assets') $stage -Recurse
  $m = $template.Replace('{NAME}', $id.name).Replace('{PUBLISHER}', $id.publisher).Replace('{VERSION}', $msixVer).
    Replace('{ARCH}', $arch).Replace('{DISPLAY}', [Security.SecurityElement]::Escape($id.displayName)).
    Replace('{PUBDISPLAY}', [Security.SecurityElement]::Escape($id.publisherDisplayName))
  Set-Content (Join-Path $stage 'AppxManifest.xml') $m -Encoding UTF8
  & $makeappx pack /o /d $stage /p (Join-Path $bundleDir "Nori_${msixVer}_$arch.msix")
  if ($LASTEXITCODE) { throw "makeappx pack failed for $arch" }
}

$bundle = Join-Path $out "Nori_$msixVer.msixbundle"
& $makeappx bundle /o /d $bundleDir /p $bundle /bv $msixVer
if ($LASTEXITCODE) { throw 'makeappx bundle failed' }

# A self-signed copy of the x64 package, only for testing on your own PC (the Store doesn't need it).
$x64 = Join-Path $bundleDir "Nori_${msixVer}_x64.msix"
if (Test-Path $x64) {
  $test = Join-Path $out 'test'; New-Item -ItemType Directory -Force $test | Out-Null
  $cert = New-SelfSignedCertificate -Type Custom -Subject $id.publisher -KeyUsage DigitalSignature `
    -FriendlyName 'Nori test signing' -CertStoreLocation 'Cert:\CurrentUser\My' `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
  $pwd = ConvertTo-SecureString -String 'nori-test' -Force -AsPlainText
  $pfx = Join-Path $env:TEMP 'nori-test.pfx'
  Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $pwd | Out-Null
  Export-Certificate -Cert $cert -FilePath (Join-Path $test 'NoriTest.cer') | Out-Null
  $signed = Join-Path $test "Nori_${msixVer}_x64_test.msix"
  Copy-Item $x64 $signed
  & $signtool sign /fd SHA256 /f $pfx /p 'nori-test' $signed
  if ($LASTEXITCODE) { throw 'signtool failed' }
  Remove-Item $pfx
}
Get-ChildItem $out -Recurse -Include *.msix, *.msixbundle, *.cer | ForEach-Object { '{0}  {1:N0} KB' -f $_.FullName, ($_.Length / 1KB) }
