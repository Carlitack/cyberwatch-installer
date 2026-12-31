# Ouvre le programme compilé et photographie sa fenêtre : il doit démarrer et rester ouvert.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Image)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Name Native -Namespace Win -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
public struct RECT { public int Left, Top, Right, Bottom; }
'@
$app = Start-Process (Resolve-Path $Exe) -PassThru
try {
    Start-Sleep 20
    if ($app.HasExited) { throw "Le programme s'est fermé seul (code $($app.ExitCode))" }
    $app.Refresh()
    if (-not $app.MainWindowTitle) { throw 'Aucune fenêtre' }
    [void][Win.Native]::SetForegroundWindow($app.MainWindowHandle)
    Start-Sleep 1
    $r = New-Object Win.Native+RECT
    [void][Win.Native]::GetWindowRect($app.MainWindowHandle, [ref]$r)
    $photo = New-Object System.Drawing.Bitmap ($r.Right - $r.Left), ($r.Bottom - $r.Top)
    [System.Drawing.Graphics]::FromImage($photo).CopyFromScreen($r.Left, $r.Top, 0, 0, $photo.Size)
    $photo.Save((Join-Path (Get-Location) $Image))
    Write-Output "Fenêtre : $($app.MainWindowTitle)"
} finally { if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force } }
