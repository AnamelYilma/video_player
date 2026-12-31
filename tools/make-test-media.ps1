# Generates small test media files for verifying PRD requirements.
# Uses FFmpeg (must be installed). Output goes to .\test-media\ (gitignored).

param(
    [string]$OutDir = "C:\workplace\coding\video_player\test-media"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$seriesDir = Join-Path $OutDir "Series"
$musicDir = Join-Path $OutDir "Music"
$mixedDir = Join-Path $OutDir "Mixed"
New-Item -ItemType Directory -Force -Path $seriesDir, $musicDir, $mixedDir | Out-Null

function Run-FFmpeg {
    param([string[]]$FFArgs)
    & ffmpeg -hide_banner -loglevel error -y @FFArgs
    if ($LASTEXITCODE -ne 0) {
        throw "ffmpeg failed: $($FFArgs -join ' ')"
    }
}

Write-Host "Generating video test files..."

# 1. Standard 1080p dark/bright sample (6s) for visual + perf benchmark
Run-FFmpeg @(
    "-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=30:duration=6",
    "-f", "lavfi", "-i", "sine=frequency=440:duration=6",
    "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
    "-c:a", "aac", "-shortest",
    (Join-Path $OutDir "sample-1080p.mp4")
)

# 2. Pure white clip (3s) to check controls contrast (UI-4)
Run-FFmpeg @(
    "-f", "lavfi", "-i", "color=c=white:s=1280x720:r=24:d=3",
    "-f", "lavfi", "-i", "sine=frequency=330:duration=3",
    "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
    "-c:a", "aac", "-shortest",
    (Join-Path $OutDir "white-scene.mp4")
)

# 3. Dark clip (4s) to check Video light (PLY-5)
Run-FFmpeg @(
    "-f", "lavfi", "-i", "color=c=#181820:s=1280x720:r=24:d=4",
    "-f", "lavfi", "-i", "sine=frequency=220:duration=4",
    "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
    "-c:a", "aac", "-shortest",
    (Join-Path $OutDir "dark-scene.mp4")
)

# 4. MKV with 2 audio languages (kor + eng) + embedded SRT subtitle (LNG-1..3)
$srtEmbed = Join-Path $OutDir "embed.srt"
Set-Content -Path $srtEmbed -Encoding UTF8 -Value @"
1
00:00:00,200 --> 00:00:02,500
Hello from embedded subtitles

2
00:00:02,700 --> 00:00:05,500
ሰላም — Korean/English audio test
"@

Run-FFmpeg @(
    "-f", "lavfi", "-i", "testsrc=size=1280x720:rate=24:duration=6",
    "-f", "lavfi", "-i", "sine=frequency=300:duration=6",
    "-f", "lavfi", "-i", "sine=frequency=600:duration=6",
    "-i", $srtEmbed,
    "-map", "0:v", "-map", "1:a", "-map", "2:a", "-map", "3:s",
    "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
    "-c:a", "aac", "-c:s", "srt",
    "-metadata:s:a:0", "language=kor", "-metadata:s:a:0", "title=Korean",
    "-metadata:s:a:1", "language=eng", "-metadata:s:a:1", "title=English",
    "-metadata:s:s:0", "language=eng", "-metadata:s:s:0", "title=English",
    (Join-Path $OutDir "multi-audio.mkv")
)
Remove-Item -Force $srtEmbed

# 5. Sidecar subtitle matching multi-audio.mkv (LNG-4)
Set-Content -Path (Join-Path $OutDir "multi-audio.am.srt") -Encoding UTF8 -Value @"
1
00:00:00,200 --> 00:00:03,000
Sidecar Amharic subtitle: ሰላም ዓለም
"@

# 6. Mixed folder for Auto playlist (LST-3) + natural order (LST-4)
foreach ($ep in @("Show.S01E01.mp4", "Show.S01E02.mp4", "Show.S01E10.mp4", "OtherMovie.2026.mp4")) {
    Run-FFmpeg @(
        "-f", "lavfi", "-i", "testsrc=size=640x360:rate=24:duration=3",
        "-f", "lavfi", "-i", "sine=frequency=400:duration=3",
        "-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p",
        "-c:a", "aac", "-shortest",
        (Join-Path $mixedDir $ep)
    )
}

# 7. Amharic filename test (REL-3)
$amFile = Join-Path $OutDir "ሙከራ-ቪዲዮ.mp4"
Copy-Item -Force (Join-Path $mixedDir "Show.S01E01.mp4") $amFile

# 8. Music files (LST-8)
foreach ($song in @("Track 1.mp3", "Track 2.mp3", "Track 10.mp3")) {
    Run-FFmpeg @(
        "-f", "lavfi", "-i", "sine=frequency=440:duration=3",
        "-c:a", "libmp3lame", "-b:a", "64k",
        (Join-Path $musicDir $song)
    )
}
Run-FFmpeg @(
    "-f", "lavfi", "-i", "sine=frequency=523:duration=3",
    "-c:a", "flac",
    (Join-Path $musicDir "Sample.flac")
)

# 9. Damaged/corrupted file (REL-1)
[System.IO.File]::WriteAllBytes((Join-Path $OutDir "broken.mp4"), [byte[]](0x00, 0x01, 0x02, 0xDE, 0xAD, 0xBE, 0xEF))

Write-Host "Done! Test media created in $OutDir"
Get-ChildItem -Recurse $OutDir -File | Select-Object FullName, Length | Format-Table -AutoSize
