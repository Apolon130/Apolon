# Install-PresentMon.ps1 - downloads the latest PresentMon console exe from GitHub into C:\RustOS\tools. ASCII only.
#   powershell -ExecutionPolicy Bypass -File .\Install-PresentMon.ps1
param([string]$Dest = 'C:\RustOS\tools')

$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
try {
    New-Item -ItemType Directory -Path $Dest -Force | Out-Null
    Write-Host 'Looking up the latest PresentMon release on GitHub...'
    $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/GameTechDev/PresentMon/releases/latest' -Headers @{ 'User-Agent' = 'RustOS-installer' }
    Write-Host ('Latest release: ' + $rel.tag_name)

    # The console tool is a plain .exe asset (for example PresentMon-2.x.x-x64.exe); skip installers (.msi) and zips.
    $asset = $rel.assets | Where-Object { $_.name -match '^PresentMon.*x64.*\.exe$' -and $_.name -notmatch 'Install|Setup' } | Select-Object -First 1
    if (-not $asset) {
        Write-Host 'Could not find a console .exe in this release. Assets found:' -ForegroundColor Yellow
        $rel.assets | ForEach-Object { Write-Host ('  ' + $_.name) }
        Write-Host 'Download the console exe manually from https://github.com/GameTechDev/PresentMon/releases and put it in' $Dest
        exit 1
    }
    $out = Join-Path $Dest $asset.name
    Write-Host ('Downloading ' + $asset.name + ' ...')
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $out -UseBasicParsing
    Unblock-File -LiteralPath $out -ErrorAction SilentlyContinue
    $mb = [math]::Round((Get-Item -LiteralPath $out).Length / 1MB, 1)
    Write-Host ('Done: ' + $out + ' (' + $mb + ' MB)') -ForegroundColor Green
    Write-Host 'RustOS diagnostics will find it automatically. Record as Administrator.'
} catch {
    Write-Host ('FAILED: ' + $_.Exception.Message) -ForegroundColor Red
    Write-Host 'Manual way: https://github.com/GameTechDev/PresentMon/releases -> download the console exe -> put into' $Dest
    exit 1
}
