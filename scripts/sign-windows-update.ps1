param(
  [Parameter(Mandatory)][ValidateSet("windows-user","windows-system")][string]$Channel,
  [Parameter(Mandatory)][string]$Tag
)
$ErrorActionPreference = 'Stop'
if ($Tag -notmatch '^v\d+\.\d+\.\d+$') { throw 'Invalid version tag' }
$version = $Tag.Substring(1)
$ending = if ($Channel -eq 'windows-user') { '_x64_user-setup.exe' } else { '_x64-setup.exe' }
$files = @(Get-ChildItem -LiteralPath 'target/release/bundle/nsis' -File | Where-Object { $_.Name.EndsWith($ending) })
if ($files.Count -ne 1) { throw 'Expected exactly one installer' }
$exe = $files[0].FullName
if ((Get-AuthenticodeSignature -LiteralPath $exe).Status -ne 'Valid') { throw 'Invalid Windows signature' }
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$assets = gh release view $Tag --repo $env:GITHUB_REPOSITORY --json assets | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Cannot read draft assets' }
$match = @($assets.assets | Where-Object { $_.name.EndsWith($ending) -and $_.digest -eq "sha256:$sha" })
if ($match.Count -ne 1) { throw 'Draft installer does not match local signed file' }
& ./ui/node_modules/.bin/tauri.cmd signer sign --app-version $version $exe
if ($LASTEXITCODE) { throw 'Updater signature failed' }
$signature = (Get-Content -LiteralPath "$exe.sig" -Raw).Trim()
if (!$signature) { throw 'Missing signature' }
$manifest = @{
  version = $version
  pub_date = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
  notes = "Open Frame Studio $Tag"
  platforms = @{
    'windows-x86_64' = @{
      signature = $signature
      url = "https://github.com/$env:GITHUB_REPOSITORY/releases/download/$Tag/$($match[0].name)"
    }
  }
}
$manifest | ConvertTo-Json -Depth 6 | Set-Content "$Channel.json" -Encoding utf8NoBOM
gh release upload $Tag "$Channel.json" --repo $env:GITHUB_REPOSITORY --clobber
if ($LASTEXITCODE) { throw 'Updater manifest upload failed' }
