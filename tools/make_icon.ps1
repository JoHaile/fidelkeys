# Generates the app icon assets from the same design as the runtime tray
# icons: a coloured circle with a bold white glyph (Ebrima).
#
#   assets/icon/fidelkeys.ico        multi-size icon embedded into FidelKeys.exe
#   assets/icon/fidelkeys_16.png     README / docs previews
#   assets/icon/fidelkeys_32.png
#   assets/icon/fidelkeys_256.png
#   assets/icon/tray-icons.png       the three tray icons (English, SERA, Power)
#
# Usage: powershell -ExecutionPolicy Bypass -File tools\make_icon.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$outDir = Join-Path $root 'assets\icon'
New-Item -ItemType Directory -Force $outDir | Out-Null

function New-GlyphBitmap([int]$size, [string]$glyph, [int]$r, [int]$g, [int]$b) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $gr = [System.Drawing.Graphics]::FromImage($bmp)
    $gr.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $gr.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $gr.Clear([System.Drawing.Color]::Transparent)
    $inset = [float]($size * 0.04)
    $brush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, $r, $g, $b))
    $gr.FillEllipse($brush, $inset, $inset, [float]($size - 2 * $inset), [float]($size - 2 * $inset))
    $font = New-Object System.Drawing.Font('Ebrima', [float]($size * 0.75), [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
    $white = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::White)
    $fmt = New-Object System.Drawing.StringFormat
    $fmt.Alignment = [System.Drawing.StringAlignment]::Center
    $fmt.LineAlignment = [System.Drawing.StringAlignment]::Center
    $fmt.FormatFlags = [System.Drawing.StringFormatFlags]::NoWrap
    $rect = New-Object System.Drawing.RectangleF(0, 0, [float]$size, [float]$size)
    $gr.DrawString($glyph, $font, $white, $rect, $fmt)
    $font.Dispose(); $white.Dispose(); $brush.Dispose(); $fmt.Dispose(); $gr.Dispose()
    return $bmp
}

function Get-PngBytes($bmp) {
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bytes = $ms.ToArray()
    $ms.Dispose()
    return , $bytes
}

# --- App icon: green circle (RGB 21,128,61) with white "ሰ" -----------------
$icoSizes = 16, 20, 24, 32, 40, 48, 64, 128, 256
$pngs = @{}
foreach ($s in $icoSizes) {
    $bmp = New-GlyphBitmap $s ([string][char]0x1230) 21 128 61
    $pngs[$s] = Get-PngBytes $bmp
    if ($s -in 16, 32, 256) {
        $bmp.Save((Join-Path $outDir "fidelkeys_$s.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    }
    $bmp.Dispose()
}

# ICO container with PNG-compressed entries (supported since Windows Vista).
$icoPath = Join-Path $outDir 'fidelkeys.ico'
$fs = [System.IO.File]::Create($icoPath)
$bw = New-Object System.IO.BinaryWriter($fs)
$bw.Write([uint16]0)
$bw.Write([uint16]1)
$bw.Write([uint16]$icoSizes.Count)
$offset = 6 + 16 * $icoSizes.Count
foreach ($s in $icoSizes) {
    [byte[]]$data = $pngs[$s]
    $dim = if ($s -ge 256) { 0 } else { $s }
    $bw.Write([byte]$dim); $bw.Write([byte]$dim)
    $bw.Write([byte]0); $bw.Write([byte]0)
    $bw.Write([uint16]1); $bw.Write([uint16]32)
    $bw.Write([uint32]$data.Length); $bw.Write([uint32]$offset)
    $offset += $data.Length
}
foreach ($s in $icoSizes) { $bw.Write([byte[]]$pngs[$s]) }
$bw.Dispose(); $fs.Dispose()

# --- Tray icon strip for the README: English, Phonetic (SERA), Power Ge'ez --
$tile = 64; $gap = 24
$strip = New-Object System.Drawing.Bitmap(($tile * 3 + $gap * 2), $tile, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$sg = [System.Drawing.Graphics]::FromImage($strip)
$sg.Clear([System.Drawing.Color]::Transparent)
$specs = @(
    @{ Glyph = 'A'; R = 96;  G = 96;  B = 96  },
    @{ Glyph = [string][char]0x1230; R = 21; G = 128; B = 61 },
    @{ Glyph = [string][char]0x130D; R = 180; G = 83;  B = 9  }
)
for ($i = 0; $i -lt $specs.Count; $i++) {
    $sp = $specs[$i]
    $bmp = New-GlyphBitmap $tile $sp.Glyph $sp.R $sp.G $sp.B
    $sg.DrawImage($bmp, ($i * ($tile + $gap)), 0, $tile, $tile)
    $bmp.Dispose()
}
$sg.Dispose()
$strip.Save((Join-Path $outDir 'tray-icons.png'), [System.Drawing.Imaging.ImageFormat]::Png)
$strip.Dispose()

Write-Host "icon assets written to $outDir"
