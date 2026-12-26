# Tải công cụ cho qvideo vào thư mục cong-cu cạnh file này: FFmpeg,
# whisper.cpp, mô hình nghe tiếng nói. Không cài vào Windows, không cần quyền
# quản trị; muốn gỡ thì xóa thư mục cong-cu. Chạy lại thì bỏ qua phần đã có.
#
#   powershell -ExecutionPolicy Bypass -File cai-dat.ps1
# Có card NVIDIA thì lấy whisper.cpp bản CUDA và mô hình lớn large-v3 (khoảng
# 3 GB, nghe kỹ nhất). Không có card thì lấy bản CPU và mô hình rút gọn.
#
#   ... -MoHinh large-v3-turbo-q5_0   mô hình rút gọn, nhanh hơn
#   ... -KhongGpu                     coi như máy không có card
param(
    [string]$MoHinh = '',
    [switch]$KhongGpu
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$dir = Join-Path $PSScriptRoot 'cong-cu'
New-Item -ItemType Directory -Force $dir | Out-Null
$gpu = (-not $KhongGpu) -and [bool](Get-Command nvidia-smi -ErrorAction SilentlyContinue)
if (-not $MoHinh) { $MoHinh = if ($gpu) { 'large-v3' } else { 'large-v3-turbo-q5_0' } }

# Tải về tên tạm, so SHA-256 rồi mới đặt tên thật.
function Get-Checked([string]$Url, [string]$Path, [string]$Sha256) {
    if (-not $Sha256) { throw "Không có SHA-256 để kiểm $Url, dừng lại." }
    $part = "$Path.tai-do"
    Write-Host "Tải $Url"
    & curl.exe -fL --retry 3 -o $part $Url
    if ($LASTEXITCODE -ne 0) { throw "Tải không được: $Url" }
    $got = (Get-FileHash $part -Algorithm SHA256).Hash
    if ($got -ne $Sha256.Trim()) {
        Remove-Item $part
        throw "SHA-256 không khớp: $Url"
    }
    Move-Item -Force $part $Path
}

function Expand-Into([string]$Zip, [string]$Name) {
    Expand-Archive -Force $Zip (Join-Path $dir $Name)
    Remove-Item $Zip
}

function Test-Tool([string]$Name) {
    [bool](Get-ChildItem $dir -Recurse -Filter $Name | Select-Object -First 1)
}

# FFmpeg, bản dựng của gyan.dev (ffmpeg.org dẫn tới), lấy ở GitHub của họ.
if (-not (Test-Tool 'ffmpeg.exe')) {
    $r = Invoke-RestMethod 'https://api.github.com/repos/GyanD/codexffmpeg/releases/latest'
    $pick = $r.assets | Where-Object { $_.name -match '^ffmpeg-.*essentials_build\.zip$' } | Select-Object -First 1
    if (-not $pick) { throw 'Không thấy bản FFmpeg essentials.' }
    Get-Checked $pick.browser_download_url "$dir\ffmpeg.zip" ($pick.digest -replace '^sha256:', '')
    Expand-Into "$dir\ffmpeg.zip" 'ffmpeg'
}

# whisper.cpp: bản phát hành mới nhất có file dựng sẵn cho Windows x64.
if (-not (Test-Tool 'whisper-cli.exe')) {
    $releases = Invoke-RestMethod 'https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=30'
    $pick = $null
    foreach ($r in $releases) {
        $zips = @($r.assets | Where-Object { $_.name -match '^whisper-.*x64\.zip$' -and $_.name -notmatch 'arm64' })
        if ($gpu) { $pick = $zips | Where-Object { $_.name -match 'cuda|cublas' } | Sort-Object name -Descending | Select-Object -First 1 }
        if (-not $pick) { $pick = $zips | Where-Object { $_.name -match 'blas|cpu|bin-x64|bin-win-x64' -and $_.name -notmatch 'cuda|cublas|vulkan' } | Sort-Object name | Select-Object -First 1 }
        if ($pick) {
            Write-Host "whisper.cpp $($r.tag_name): $($pick.name)"
            break
        }
    }
    if (-not $pick) { throw 'Không thấy bản whisper.cpp dựng sẵn cho Windows x64.' }
    Get-Checked $pick.browser_download_url "$dir\whisper.zip" ($pick.digest -replace '^sha256:', '')
    Expand-Into "$dir\whisper.zip" 'whisper'
}

# Mô hình: Hugging Face ghi SHA-256 của file lớn trong X-Linked-ETag.
function Get-Model([string]$Repo, [string]$File) {
    if (Test-Path "$dir\$File") { return }
    $url = "https://huggingface.co/$Repo/resolve/main/$File"
    $tag = (& curl.exe -fsSI $url) | Where-Object { $_ -match '^x-linked-etag:' } | Select-Object -First 1
    Get-Checked $url "$dir\$File" ($tag -replace '^[^"]*"|"\s*$', '')
}
Get-Model 'ggerganov/whisper.cpp' "ggml-$MoHinh.bin"
Get-Model 'ggml-org/whisper-vad' 'ggml-silero-v6.2.0.bin'

Write-Host "Xong. Chạy tiếp: .\qvideo.exe kiem"
