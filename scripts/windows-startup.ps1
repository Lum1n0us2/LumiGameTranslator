param([Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$runtime = Get-ChildItem "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application\*\msedgewebview2.exe" -ErrorAction SilentlyContinue
if (!$runtime) {
    $installer = Join-Path $env:RUNNER_TEMP 'MicrosoftEdgeWebview2Setup.exe'
    Invoke-WebRequest -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $installer
    $sig = Get-AuthenticodeSignature $installer
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation,') { throw 'Invalid WebView2 signature' }
    $setup = Start-Process $installer -ArgumentList '/silent','/install' -Wait -PassThru
    if ($setup.ExitCode) { throw "WebView2 setup failed $($setup.ExitCode)" }
}
python -m pip install --quiet pywinauto==0.6.9 Pillow
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$env:PYTHONUTF8 = "1"
python tests/windows_startup.py "LumiTrans-$Version-windows-x64.zip" $Version
exit $LASTEXITCODE
