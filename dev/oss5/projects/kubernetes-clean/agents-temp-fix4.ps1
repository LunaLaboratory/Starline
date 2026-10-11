$ErrorActionPreference = "Stop"

function Get-DirByCodes($codes) {
  foreach ($d in [System.IO.Directory]::GetDirectories("C:\Users\neko-\OneDrive")) {
    $n = [System.IO.Path]::GetFileName($d)
    $c = ($n.ToCharArray() | ForEach-Object { [int]$_ }) -join ","
    if ($c -eq $codes) { return $d }
  }
  return $null
}

$real = Get-DirByCodes "12489,12461,12517,12513,12531,12488"
$phantom = Get-DirByCodes "12489,12461,12513,12531,12488"
if (-not $real) { throw "real dir not found" }
if (-not $phantom) { Write-Output "NO-PHANTOM-ROOT"; exit 0 }

$rel = "GitHub\Alice\dev\oss5\projects\kubernetes-clean"
$log = @()
foreach ($f in @("internal\cel\numbers.go")) {
  $src = Join-Path $phantom "$rel\$f"
  $dst = Join-Path $real "$rel\$f"
  if (Test-Path -LiteralPath $src) {
    if (Test-Path -LiteralPath $dst) { throw "dest exists: $dst" }
    [System.IO.File]::Move($src, $dst)
    $log += "moved: $f"
  } else { $log += "absent: $f" }
}
foreach ($sub in @("internal\cel", "internal", "")) {
  $p = if ($sub -eq "") { Join-Path $phantom $rel } else { Join-Path (Join-Path $phantom $rel) $sub }
  if (Test-Path -LiteralPath $p) {
    $entries = [System.IO.Directory]::GetFileSystemEntries($p)
    if ($entries.Count -eq 0) { [System.IO.Directory]::Delete($p, $false); $log += "deleted empty: $p" }
    else { $log += "not empty (kept): $p" }
  }
}
$file = "C:\Users\neko-\AppData\Local\Temp\opencode\kubb1-fix4.txt"
[System.IO.File]::WriteAllLines($file, $log, [System.Text.Encoding]::ASCII)
Write-Output "fix4 done"
