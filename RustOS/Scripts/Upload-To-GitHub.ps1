# Upload-To-GitHub.ps1 - uploads the project source to GitHub (git init, commit, push). ASCII only.
# Needs: Git for Windows and a GitHub login. The easiest login is GitHub CLI once:  gh auth login
# Run as a FILE from anywhere:
#   powershell -ExecutionPolicy Bypass -File .\scripts\Upload-To-GitHub.ps1
#   -Repo owner/name   (default Apolon130/Boost)
#   -Message "text"    (commit message, default: Update)
#   -Release N         (after the push also build and publish release N with Publish-Release.ps1)
param(
    [string]$Repo = 'Apolon130/Boost',
    [string]$Message = 'Update',
    [int]$Release = 0
)

# Keep the window open and save a log, so errors can be read (the window used to close at once).
$script:LogFile = Join-Path $env:TEMP 'apolon-upload.log'
try { Start-Transcript -Path $script:LogFile -Force | Out-Null } catch { }
trap {
    Write-Host ''
    Write-Host ('ERROR: ' + $_.Exception.Message) -ForegroundColor Red
    Write-Host ('Log file: ' + $script:LogFile)
    try { Stop-Transcript | Out-Null } catch { }
    Read-Host 'Press Enter to close'
    exit 1
}
$ErrorActionPreference = 'Stop'
if ($Repo -notmatch '^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$') { throw 'Repo must look like owner/name' }
if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'Git is not installed. Install it: winget install Git.Git' }

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
Set-Location -LiteralPath $root
if (-not (Test-Path -LiteralPath (Join-Path $root 'Cargo.toml'))) { throw "Cargo.toml not found in $root" }

# Never upload build output or installers.
$ign = Join-Path $root '.gitignore'
if (-not (Test-Path -LiteralPath $ign)) { Set-Content -LiteralPath $ign -Value @('target/', 'dist/', '*.zip', '*.exe', '*.log') -Encoding ASCII }

if (-not (Test-Path -LiteralPath (Join-Path $root '.git'))) {
    git init -b main | Out-Host
}
if (-not (git config user.name)) { git config user.name 'Apolon130' }
if (-not (git config user.email)) { git config user.email 'apolon130@users.noreply.github.com' }

$url = "https://github.com/$Repo.git"
$has = git remote 2>$null | Where-Object { $_ -eq 'origin' }
if ($has) { git remote set-url origin $url } else { git remote add origin $url }

git add -A
$dirty = git status --porcelain
if ($dirty) {
    git commit -m $Message | Out-Host
} else {
    Write-Host 'Nothing new to commit.'
}

# Use the GitHub CLI login for git if gh is available.
if (Get-Command gh -ErrorAction SilentlyContinue) { gh auth setup-git 2>$null | Out-Null }

Write-Host "Pushing to $url ..."
git push -u origin main
if ($LASTEXITCODE -ne 0) {
    Write-Host 'Push was refused. If the repo already has files (README, license), run once:  git pull origin main --allow-unrelated-histories  and run this script again.' -ForegroundColor Yellow
    Read-Host 'Press Enter to close'
    exit 1
}
Write-Host "Source uploaded: https://github.com/$Repo" -ForegroundColor Green

if ($Release -gt 0) {
    & (Join-Path $here 'Publish-Release.ps1') -Build $Release -Repo $Repo -Notes $Message
}

Write-Host ''
Write-Host 'Done. Log file: ' $script:LogFile
try { Stop-Transcript | Out-Null } catch { }
Read-Host 'Press Enter to close'
