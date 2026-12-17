# Misst CPU und RAM von Prisma im Leerlauf (prisma.exe + seine WebView2-Prozesse).
# Aufruf:  powershell -ExecutionPolicy Bypass -File scripts\measure-idle.ps1 [-Seconds 15]
param([int]$Seconds = 15)

function Get-PrismaProcessIds {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
    $ids = @($all | Where-Object Name -eq 'prisma.exe' | ForEach-Object ProcessId)
    if ($ids.Count -eq 0) { throw 'prisma.exe läuft nicht.' }
    # Kinder (WebView2) rekursiv einsammeln
    $added = $true
    while ($added) {
        $added = $false
        foreach ($p in $all) {
            if ($ids -contains $p.ParentProcessId -and -not ($ids -contains $p.ProcessId)) {
                $ids += $p.ProcessId; $added = $true
            }
        }
    }
    return $ids
}

$ids = Get-PrismaProcessIds
$start = Get-Date
$cpuStart = (Get-Process -Id $ids -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
Write-Host "Messe $Seconds s, Maus bitte nicht über das Dock bewegen ..."
Start-Sleep -Seconds $Seconds
$cpuEnd = (Get-Process -Id $ids -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
$elapsedMs = ((Get-Date) - $start).TotalMilliseconds
$cores = [Environment]::ProcessorCount
$cpuPercent = ($cpuEnd - $cpuStart) / ($elapsedMs * $cores) * 100

$perf = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $ids -contains [int]$_.IDProcess }
$ramMb = ($perf | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB

"{0} Prozesse | CPU: {1:N2} % | RAM (privat): {2:N1} MB" -f $ids.Count, $cpuPercent, $ramMb
if ($cpuPercent -lt 1 -and $ramMb -lt 150) { 'Ziel erreicht (unter 1 % CPU, unter 150 MB RAM).' } else { 'Ziel NICHT erreicht.' }
