$backendPath = Join-Path -Path $PSScriptRoot -ChildPath 'rs_judge'

if (-not (Test-Path -LiteralPath $backendPath -PathType Container)) {
    throw "Không tìm thấy thư mục backend: $backendPath"
}

Push-Location -LiteralPath $backendPath
try {
    cargo run
    $cargoExitCode = $LASTEXITCODE
}
finally {
    Pop-Location
}

if ($cargoExitCode -ne 0) {
    exit $cargoExitCode
}