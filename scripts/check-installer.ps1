# Instala, abre, atualiza com o app aberto e desinstala, conferindo cada passo. Para a pipeline: não
# rode num PC com o Telstar em uso.
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'

$folder = "$env:LOCALAPPDATA\Telstar"
$shortcut = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Telstar.lnk"

function Assert($condition, $message) {
    if (-not $condition) { throw "FALHOU: $message" }
    Write-Host "ok: $message"
}

function Wait-Until([scriptblock]$condition, $seconds = 30) {
    $end = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $end) {
        if (& $condition) { return $true }
        Start-Sleep -Milliseconds 300
    }
    return $false
}

function Test-Running { [bool](Get-Process telstar, telstar-guardian -ErrorAction SilentlyContinue) }

function Test-Healthy {
    try { [bool](Invoke-RestMethod http://127.0.0.1:7417/v1/health -TimeoutSec 2) } catch { $false }
}

function Install {
    $setup = Start-Process $Installer '/S' -Wait -PassThru
    Assert ($setup.ExitCode -eq 0) 'o instalador terminou sem erro'
}

Install
Assert (Test-Path "$folder\telstar.exe") 'app instalado'
Assert (Test-Path "$folder\telstar-guardian.exe") 'vigia ao lado do app'
Assert (Test-Path $shortcut) 'atalho no Menu Iniciar'

Start-Process "$folder\telstar.exe"
Assert (Wait-Until { Test-Healthy } 60) 'o app abriu e a API responde'
Assert (Get-Process telstar-guardian -ErrorAction SilentlyContinue) 'o vigia está em execução'

Install
Assert (-not (Test-Running)) 'a atualização encerrou o app aberto'
$log = Get-Content "$env:LOCALAPPDATA\dev.ishtarsink.telstar\logs\guardian.log" -Raw
Write-Host $log

Start-Process "$folder\telstar.exe"
Assert (Wait-Until { Test-Healthy } 60) 'o app abriu depois da atualização'
Start-Process "$folder\uninstall.exe" '/S' -Wait
Assert (Wait-Until { -not (Test-Path "$folder\telstar.exe") }) 'app removido'
Assert (-not (Test-Running)) 'nada ficou em execução'
Assert (-not (Test-Path $shortcut)) 'atalho removido'
