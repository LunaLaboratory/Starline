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
$src = Join-Path $phantom "$rel\internal\cel\parse.go"
$dstDir = Join-Path $real "$rel\internal\cel"
$log = @()

if (-not (Test-Path -LiteralPath $src)) { $log += "source absent: $src" }
elseif (Test-Path -LiteralPath (Join-Path $dstDir "parse.go")) { throw "destination parse.go already exists" }
else {
  if (-not (Test-Path -LiteralPath $dstDir)) { throw "dest dir missing: $dstDir" }
  [System.IO.File]::Move($src, (Join-Path $dstDir "parse.go"))
  $log += "moved parse.go to real tree"
  foreach ($sub in @("internal\cel", "internal", "")) {
    $p = if ($sub -eq "") { Join-Path $phantom $rel } else { Join-Path (Join-Path $phantom $rel) $sub }
    $entries = [System.IO.Directory]::GetFileSystemEntries($p)
    if ($entries.Count -eq 0) { [System.IO.Directory]::Delete($p, $false); $log += "deleted empty: $p" }
    else { $log += "NOT EMPTY, kept: $p" }
  }
}

# Show what remains in the phantom chain (we never touch projects: other sessions).
foreach ($sub in @("GitHub", "GitHub\Alice", "GitHub\Alice\dev", "GitHub\Alice\dev\oss5", "GitHub\Alice\dev\oss5\projects")) {
  $p = Join-Path $phantom $sub
  if (Test-Path -LiteralPath $p) {
    $e = [System.IO.Directory]::GetFileSystemEntries($p)
    $log += ("phantom " + $sub + " entries=" + $e.Count)
    foreach ($x in $e) { $log += ("   " + $x) }
  }
}

$file = "C:\Users\neko-\AppData\Local\Temp\opencode\kubb1-fix3.txt"
[System.IO.File]::WriteAllLines($file, $log, [System.Text.Encoding]::ASCII)
Write-Output "fix3 done"
