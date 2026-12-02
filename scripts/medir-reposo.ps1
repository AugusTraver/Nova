# Mide cuánto consume Nova en reposo (v0.9, SPEC 8): procesador y memoria
# de nova.exe, sus procesos de WebView2 (la ventana), Whisper y Piper.
#
# Uso (con Nova abierta y el panel cerrado):
#   powershell -ExecutionPolicy Bypass -File scripts\medir-reposo.ps1 -Segundos 300
#
# Solo lee: no toca Nova ni nada de la compu.
param(
    [int]$Segundos = 300,
    [int]$Cada = 5
)

$nucleos = [Environment]::ProcessorCount

function Get-ProcesosNova {
    # Los de WebView2 de Nova se reconocen por su carpeta de datos.
    Get-CimInstance Win32_Process | Where-Object {
        $_.Name -in @('nova.exe', 'whisper-server.exe', 'piper.exe') -or
        ($_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -match 'com\.augustraver\.nova')
    } | ForEach-Object {
        $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
        if ($p) {
            # Ojo: adentro de un switch, $_ es el valor del switch; por eso el nombre va aparte.
            $nombre = $_.Name
            $grupo = if ($nombre -eq 'msedgewebview2.exe') { 'webview2' } else { $nombre -replace '\.exe$', '' }
            [pscustomobject]@{ Id = $p.Id; Grupo = $grupo; Cpu = $p.TotalProcessorTime.TotalMilliseconds; Privada = $p.PrivateMemorySize64 }
        }
    }
}

$inicio = Get-ProcesosNova
if (-not $inicio) { Write-Output 'No encuentro a Nova abierta.'; exit 1 }
$reloj = [Diagnostics.Stopwatch]::StartNew()
$muestras = @()
while ($reloj.Elapsed.TotalSeconds -lt $Segundos) {
    Start-Sleep -Seconds $Cada
    $muestras += , (Get-ProcesosNova)
}
$fin = $muestras[-1]
$ms = $reloj.Elapsed.TotalMilliseconds

$grupos = $fin | Group-Object Grupo | ForEach-Object {
    $usado = 0
    foreach ($p in $_.Group) {
        $antes = $inicio | Where-Object Id -eq $p.Id
        if ($antes) { $usado += $p.Cpu - $antes.Cpu }
    }
    [pscustomobject]@{
        Proceso      = $_.Name
        Cantidad     = $_.Count
        'CPU %'      = [math]::Round(100 * $usado / ($ms * $nucleos), 2)
        'Memoria MB' = [math]::Round((($_.Group | Measure-Object Privada -Sum).Sum) / 1MB, 0)
    }
}
$total = [pscustomobject]@{
    Proceso      = 'TOTAL'
    Cantidad     = ($grupos | Measure-Object Cantidad -Sum).Sum
    'CPU %'      = [math]::Round(($grupos | Measure-Object 'CPU %' -Sum).Sum, 2)
    'Memoria MB' = ($grupos | Measure-Object 'Memoria MB' -Sum).Sum
}
Write-Output "Reposo durante $([math]::Round($ms / 1000)) s ($nucleos núcleos; CPU % es de toda la compu, memoria privada al final):"
@($grupos) + $total | Format-Table -AutoSize | Out-String -Width 120
