# Benchmarks video-player.exe against plain mpv.exe on the same 1080p video.
# Measures: working set RAM (MB), CPU % (sampled over 3s), binary size (MB), and clean exit.

param(
    [string]$AppExe = "C:\workplace\coding\video_player\target\release\video-player.exe",
    [string]$Media = "C:\workplace\coding\video_player\test-media\sample-1080p.mp4",
    [int]$WarmupSec = 2,
    [int]$SampleSec = 3
)

$ErrorActionPreference = "Stop"
$MpvExe = Join-Path $env:LOCALAPPDATA "player-dev\mpv\reference\mpv.exe"

if (-not (Test-Path $AppExe)) { throw "App exe not found: $AppExe" }
if (-not (Test-Path $MpvExe)) { throw "Plain mpv not found: $MpvExe" }
if (-not (Test-Path $Media))  { throw "Test media not found: $Media" }

function Measure-Player {
    param([string]$Label, [string]$Exe, [string[]]$ExtraArgs)
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $Exe -ArgumentList $ExtraArgs -PassThru
    Start-Sleep -Seconds $WarmupSec
    $proc.Refresh()
    if ($proc.HasExited) {
        return [PSCustomObject]@{
            Player = $Label
            RAM_MB = 0
            CPU_Pct = 0
            Status = "EXITED EARLY ($($proc.ExitCode))"
        }
    }
    $cpuStart = $proc.TotalProcessorTime.TotalMilliseconds
    Start-Sleep -Seconds $SampleSec
    $proc.Refresh()
    $cpuEnd = $proc.TotalProcessorTime.TotalMilliseconds
    $ramMb = [math]::Round($proc.WorkingSet64 / 1MB, 1)
    $cpuPct = [math]::Round((($cpuEnd - $cpuStart) / ($SampleSec * 1000.0 * [Environment]::ProcessorCount)) * 100.0, 2)

    $null = $proc.CloseMainWindow()
    Start-Sleep -Milliseconds 700
    $cleanExit = $proc.HasExited
    if (-not $cleanExit) {
        $proc.Kill()
    }
    return [PSCustomObject]@{
        Player = $Label
        RAM_MB = $ramMb
        CPU_Pct = $cpuPct
        Status = if ($cleanExit) { "OK (clean exit)" } else { "FORCE KILLED" }
    }
}

$binMb = [math]::Round((Get-Item $AppExe).Length / 1MB, 2)
Write-Host "Own binary size: $binMb MB ($AppExe)"
Write-Host "Sampling playback on $Media..."

$mpvRes = Measure-Player -Label "plain mpv" -Exe $MpvExe -ExtraArgs @("--no-config", "--loop-file=inf", "`"$Media`"")
$appRes = Measure-Player -Label "video-player" -Exe $AppExe -ExtraArgs @("`"$Media`"")

$ramDelta = [math]::Round($appRes.RAM_MB - $mpvRes.RAM_MB, 1)
$cpuDelta = [math]::Round($appRes.CPU_Pct - $mpvRes.CPU_Pct, 2)

Write-Host ""
@($mpvRes, $appRes) | Format-Table -AutoSize
Write-Host "RAM delta (video-player - plain mpv): $ramDelta MB  (target <= +25 MB)"
Write-Host "CPU delta (video-player - plain mpv): $cpuDelta pp  (target <= +1.0 pp)"
Write-Host "Own binary size: $binMb MB  (target < 10 MB)"
