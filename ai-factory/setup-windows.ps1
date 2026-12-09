$ErrorActionPreference = "Stop"

Write-Host "[JC OS Factory] Configuring Windows Ollama for WSL2..." -ForegroundColor Cyan

if (-not (Get-Command ollama -ErrorAction SilentlyContinue)) {
    throw "Ollama was not found. Install it from https://ollama.com/download/windows first."
}

[Environment]::SetEnvironmentVariable("OLLAMA_HOST", "0.0.0.0:11434", "User")
[Environment]::SetEnvironmentVariable("OLLAMA_CONTEXT_LENGTH", "65536", "User")

$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Warning "Environment variables were saved, but the firewall rule needs Administrator rights."
    Write-Host "Re-run this script in an elevated PowerShell window to create the firewall rule."
} else {
    $ruleName = "JC OS Factory - Ollama for WSL2"
    Get-NetFirewallRule -DisplayName $ruleName -ErrorAction SilentlyContinue | Remove-NetFirewallRule
    New-NetFirewallRule -DisplayName $ruleName -Direction Inbound -Action Allow -Protocol TCP -LocalPort 11434 -RemoteAddress LocalSubnet -Profile Private | Out-Null
    Write-Host "[firewall]: allowed Ollama from the private local subnet only" -ForegroundColor Green
}

Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "1. Quit Ollama completely from the system tray."
Write-Host "2. Start Ollama again so it reads the new environment variables."
Write-Host "3. Run: ollama pull qwen3-coder:30b"
Write-Host "4. Confirm it appears with: ollama list"
Write-Host ""
Write-Host "Security: port 11434 is not authenticated by Ollama. The firewall rule is limited to the Windows Private profile and local subnet. Do not expose it to the internet or use this setup on an untrusted network."
