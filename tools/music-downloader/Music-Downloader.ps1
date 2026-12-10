Add-Type -AssemblyName System.Windows.Forms

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$folderCfg = Join-Path $scriptDir "save_folder.txt"
$cookieCfg = Join-Path $scriptDir "cookies_config.txt"

function Refresh-SessionPath {
    $machinePath = [System.Environment]::GetEnvironmentVariable("Path", "Machine")
    $userPath = [System.Environment]::GetEnvironmentVariable("Path", "User")
    $env:Path = "$machinePath;$userPath"
}

function Ensure-Dependencies {
    Refresh-SessionPath
    $reqs = @(
        @{ Cmd = "yt-dlp"; WingetId = "yt-dlp.yt-dlp"; Name = "yt-dlp" },
        @{ Cmd = "ffmpeg"; WingetId = "Gyan.FFmpeg"; Name = "FFmpeg" },
        @{ Cmd = "node";   WingetId = "OpenJS.NodeJS.LTS"; Name = "Node.js (JS Runtime)" }
    )

    $missing = @()
    foreach ($r in $reqs) {
        if (-not (Get-Command $r.Cmd -ErrorAction SilentlyContinue)) {
            $missing += $r
        }
    }

    if ($missing.Count -eq 0) { return $true }

    Clear-Host
    Write-Host "============================================================" -ForegroundColor Cyan
    Write-Host "          Amberol Music Downloader - First-Time Setup       " -ForegroundColor Cyan
    Write-Host "============================================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "The following required tools are missing on this PC:" -ForegroundColor Yellow
    foreach ($m in $missing) {
        Write-Host ("  - " + $m.Name + " (" + $m.WingetId + ")") -ForegroundColor White
    }
    Write-Host ""

    if (-not (Get-Command "winget" -ErrorAction SilentlyContinue)) {
        Write-Host "Windows Package Manager (winget) was not found." -ForegroundColor Red
        Write-Host "Please install yt-dlp, FFmpeg, and Node.js manually, then re-run." -ForegroundColor Gray
        Read-Host "Press Enter to exit"
        return $false
    }

    $ans = (Read-Host "Install missing tools automatically via winget now? [Y/n]").Trim()
    if ($ans -match '^(n|no)$') { return $false }

    foreach ($m in $missing) {
        Write-Host ""
        Write-Host ("Installing " + $m.Name + "...") -ForegroundColor Cyan
        & winget install -e --id $m.WingetId --accept-package-agreements --accept-source-agreements
    }

    Refresh-SessionPath

    # Also add common WinGet Links / NodeJS paths to current session if just installed
    $extraPaths = @(
        "$env:LOCALAPPDATA\Microsoft\WinGet\Links",
        "C:\Program Files\nodejs"
    )
    foreach ($ep in $extraPaths) {
        if ((Test-Path $ep) -and ($env:Path -notlike "*$ep*")) {
            $env:Path = "$ep;$env:Path"
        }
    }

    $stillMissing = @()
    foreach ($r in $reqs) {
        if (-not (Get-Command $r.Cmd -ErrorAction SilentlyContinue)) {
            $stillMissing += $r.Name
        }
    }

    if ($stillMissing.Count -gt 0) {
        Write-Host ""
        Write-Host ("Installation finished, please close and re-open Music-Downloader.bat to refresh PATH (" + ($stillMissing -join ", ") + ").") -ForegroundColor Yellow
        Read-Host "Press Enter to exit"
        return $false
    }

    Write-Host ""
    Write-Host "All dependencies are ready!" -ForegroundColor Green
    Start-Sleep -Seconds 1
    return $true
}

if (-not (Ensure-Dependencies)) { exit 0 }

# Load or initialize default Music folder
$defaultMusic = [Environment]::GetFolderPath("MyMusic")
if ([string]::IsNullOrWhiteSpace($defaultMusic)) {
    $defaultMusic = Join-Path $env:USERPROFILE "Music"
}

$saveDir = $defaultMusic
if (Test-Path $folderCfg) {
    $saved = (Get-Content $folderCfg -Raw -ErrorAction SilentlyContinue).Trim()
    if (-not [string]::IsNullOrWhiteSpace($saved)) {
        $saveDir = $saved
    }
}
if (-not (Test-Path $saveDir)) {
    New-Item -ItemType Directory -Path $saveDir -Force -ErrorAction SilentlyContinue | Out-Null
}

# Load optional cookies setting ("", "firefox", or path to cookies.txt)
$cookieSetting = ""
if (Test-Path $cookieCfg) {
    $cookieSetting = (Get-Content $cookieCfg -Raw -ErrorAction SilentlyContinue).Trim()
}

function Pick-Folder($initial) {
    $dlg = New-Object System.Windows.Forms.FolderBrowserDialog
    $dlg.Description = "Select folder to save downloaded music"
    $dlg.SelectedPath = $initial
    $dlg.ShowNewFolderButton = $true
    if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
        Set-Content -Path $folderCfg -Value $dlg.SelectedPath -Encoding UTF8
        return $dlg.SelectedPath
    }
    return $initial
}

function Configure-Cookies($current) {
    Write-Host ""
    Write-Host "Optional YouTube Sign-in Cookies (only needed if YouTube asks to sign in):" -ForegroundColor Cyan
    Write-Host "  [1] None (Default)"
    Write-Host "  [2] Firefox Browser Cookies"
    Write-Host "  [3] Select a cookies.txt file (Chrome / Edge / Brave / Any Browser)"
    $c = (Read-Host "Choose 1, 2, or 3").Trim()
    if ($c -eq "2") {
        Set-Content -Path $cookieCfg -Value "firefox" -Encoding UTF8
        return "firefox"
    } elseif ($c -eq "3") {
        $fd = New-Object System.Windows.Forms.OpenFileDialog
        $fd.Title = "Select cookies.txt file"
        $fd.Filter = "Text files (*.txt)|*.txt|All files (*.*)|*.*"
        if ($fd.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
            Set-Content -Path $cookieCfg -Value $fd.FileName -Encoding UTF8
            return $fd.FileName
        }
        return $current
    } else {
        Set-Content -Path $cookieCfg -Value "" -Encoding UTF8
        return ""
    }
}

while ($true) {
    Clear-Host
    Write-Host "============================================================" -ForegroundColor Cyan
    Write-Host "         Amberol Music Downloader (yt-dlp + Opus)           " -ForegroundColor Cyan
    Write-Host "============================================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "  Save Folder : " -NoNewline -ForegroundColor Gray
    Write-Host $saveDir -ForegroundColor Green
    $cookieDisplay = if ([string]::IsNullOrWhiteSpace($cookieSetting)) { "None (Default)" } elseif ($cookieSetting -eq "firefox") { "Firefox Browser" } else { $cookieSetting }
    Write-Host "  Sign-in     : " -NoNewline -ForegroundColor Gray
    Write-Host $cookieDisplay -ForegroundColor DarkCyan
    Write-Host ""
    Write-Host "  Paste a YouTube or YouTube Music link and press Enter" -ForegroundColor White
    Write-Host "  [F] Change Folder   [C] Cookies   [U] Update yt-dlp   [Q] Quit" -ForegroundColor Yellow
    Write-Host ""
    $inputStr = (Read-Host "Link or Command").Trim()

    if ([string]::IsNullOrWhiteSpace($inputStr)) { continue }
    if ($inputStr -match '^(q|quit|exit)$') { break }

    if ($inputStr -match '^(f|folder)$') {
        $saveDir = Pick-Folder $saveDir
        continue
    }

    if ($inputStr -match '^(c|cookie|cookies)$') {
        $cookieSetting = Configure-Cookies $cookieSetting
        continue
    }

    if ($inputStr -match '^(u|update)$') {
        Write-Host "`nUpdating yt-dlp..." -ForegroundColor Cyan
        & yt-dlp -U
        Write-Host ""
        Read-Host "Press Enter to continue"
        continue
    }

    if ($inputStr -notmatch '^https?://') {
        Write-Host "`nPlease paste a valid YouTube or YouTube Music URL (starting with http:// or https://)." -ForegroundColor Red
        Start-Sleep -Seconds 2
        continue
    }

    $downloadPlaylist = $false
    if ($inputStr -match 'list=') {
        Write-Host ""
        Write-Host "Playlist detected in link!" -ForegroundColor Yellow
        Write-Host "  [1] Download ONLY this single song"
        Write-Host "  [2] Download the COMPLETE playlist"
        $choice = (Read-Host "Choose 1 or 2 [default: 2]").Trim()
        $downloadPlaylist = ($choice -ne "1")
    }

    if (-not (Test-Path $saveDir)) {
        New-Item -ItemType Directory -Path $saveDir -Force -ErrorAction SilentlyContinue | Out-Null
    }

    $argsList = @(
        "--js-runtimes", "node",
        "-x",
        "--audio-format", "opus",
        "--audio-quality", "0",
        "--add-metadata",
        "--embed-thumbnail",
        "--convert-thumbnails", "jpg",
        "-o", "$saveDir\%(artist,uploader)s - %(title)s.%(ext)s"
    )

    if (-not $downloadPlaylist) {
        $argsList = @("--no-playlist") + $argsList
    } else {
        $argsList += "--yes-playlist"
    }

    if ($cookieSetting -eq "firefox") {
        $argsList += @("--cookies-from-browser", "firefox")
    } elseif (-not [string]::IsNullOrWhiteSpace($cookieSetting) -and (Test-Path $cookieSetting)) {
        $argsList += @("--cookies", $cookieSetting)
    }

    # Ensure crisp 1:1 square cover art for all YouTube & YouTube Music links
    $argsList += @("--ppa", "ThumbnailsConvertor+ffmpeg_o:-vf scale=w=720:h=720:force_original_aspect_ratio=increase,crop=720:720")

    $argsList += $inputStr

    Write-Host ""
    Write-Host "Downloading to: $saveDir" -ForegroundColor Cyan
    Write-Host ""

    & yt-dlp @argsList

    Write-Host ""
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Done! Saved to $saveDir" -ForegroundColor Green
    } else {
        Write-Host "Download finished with errors (exit code $LASTEXITCODE). Tip: If YouTube asked to sign in, press [C] to configure cookies." -ForegroundColor Red
    }
    Write-Host ""
    Read-Host "Press Enter to download another song/playlist"
}
