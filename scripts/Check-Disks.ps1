# RustOS: report about disks and the page file (read-only, changes nothing).
# Run as a file:  powershell -ExecutionPolicy Bypass -File .\Check-Disks.ps1
# The report is saved to the Desktop as RustOS-disks-report.txt.
$ErrorActionPreference = 'SilentlyContinue'
$out = New-Object System.Collections.Generic.List[string]
function Add-Line([string]$s) { $out.Add($s) }

Add-Line '=== Physical disks ==='
Get-PhysicalDisk | ForEach-Object {
    Add-Line ('{0} | type: {1} | bus: {2} | {3} GB | health: {4}' -f $_.FriendlyName, $_.MediaType, $_.BusType, [math]::Round($_.Size / 1GB), $_.HealthStatus)
}

Add-Line ''
Add-Line '=== Drive letters and the disk they live on ==='
Get-Partition | Where-Object { $_.DriveLetter } | ForEach-Object {
    $pd = Get-Disk -Number $_.DiskNumber
    $phys = Get-PhysicalDisk | Where-Object { $_.FriendlyName -eq $pd.FriendlyName } | Select-Object -First 1
    $vol = Get-Volume -DriveLetter $_.DriveLetter
    Add-Line ('{0}: disk #{1} ({2}) type: {3} | free {4} GB of {5} GB' -f $_.DriveLetter, $_.DiskNumber, $pd.FriendlyName, $phys.MediaType, [math]::Round($vol.SizeRemaining / 1GB), [math]::Round($vol.Size / 1GB))
}

Add-Line ''
Add-Line '=== Page file usage (MB) ==='
Get-CimInstance Win32_PageFileUsage | ForEach-Object {
    Add-Line ('{0} | size {1} | now {2} | peak {3}' -f $_.Name, $_.AllocatedBaseSize, $_.CurrentUsage, $_.PeakUsage)
}

Add-Line ''
Add-Line '=== Memory now (MB) ==='
$os = Get-CimInstance Win32_OperatingSystem
Add-Line ('total {0} | free {1} | commit limit {2} | commit in use {3}' -f [int]($os.TotalVisibleMemorySize / 1024), [int]($os.FreePhysicalMemory / 1024), [int]($os.TotalVirtualMemorySize / 1024), [int](($os.TotalVirtualMemorySize - $os.FreeVirtualMemory) / 1024))

Add-Line ''
Add-Line '=== Game folders found (Steam/Epic default places) ==='
foreach ($p in @('C:\Program Files (x86)\Steam\steamapps\common', 'D:\Steam\steamapps\common', 'D:\SteamLibrary\steamapps\common', 'E:\SteamLibrary\steamapps\common', 'C:\Program Files\Epic Games', 'D:\Epic Games')) {
    if (Test-Path -LiteralPath $p) {
        Add-Line $p
        Get-ChildItem -LiteralPath $p -Directory | Where-Object { $_.Name -match 'PUBG|Counter-Strike' } | ForEach-Object { Add-Line ('   ' + $_.FullName) }
    }
}

$desk = [Environment]::GetFolderPath('Desktop')
$file = Join-Path $desk 'RustOS-disks-report.txt'
$out | Out-File -FilePath $file -Encoding UTF8
$out | ForEach-Object { Write-Host $_ }
Write-Host ''
Write-Host ('Saved: ' + $file) -ForegroundColor Green
