$ErrorActionPreference = "Stop"

$ProjectRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$CargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
if ($CargoCommand) {
    $CargoExe = $CargoCommand.Source
} else {
    $CargoExe = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
}
if (-not (Test-Path -LiteralPath $CargoExe)) {
    throw "Cargo was not found. Install the Rust stable toolchain first."
}

$VsWhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path -LiteralPath $VsWhere) {
    $VsInstall = & $VsWhere -latest -products "*" -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($VsInstall) {
        $VsDevCmd = Join-Path $VsInstall "Common7\Tools\VsDevCmd.bat"
        if (Test-Path -LiteralPath $VsDevCmd) {
            $VsEnvironment = & $env:ComSpec /d /s /c "`"$VsDevCmd`" -no_logo -arch=x64 -host_arch=x64 && set"
            if ($LASTEXITCODE -ne 0) {
                throw "Could not initialize the Visual C++ build environment."
            }
            foreach ($Line in $VsEnvironment) {
                $Split = $Line.IndexOf("=")
                if ($Split -gt 0) {
                    $Name = $Line.Substring(0, $Split)
                    $Value = $Line.Substring($Split + 1)
                    Set-Item -Path "Env:$Name" -Value $Value
                }
            }
        }
    }
}

Push-Location $ProjectRoot
try {
    & $CargoExe build --release
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo release build failed with exit code $LASTEXITCODE."
    }

    $Binary = Join-Path $ProjectRoot "target\release\fortnite-ping-tester.exe"
    if (-not (Test-Path -LiteralPath $Binary)) {
        throw "The release executable was not created at $Binary."
    }

    $Dist = Join-Path $ProjectRoot "dist"
    New-Item -ItemType Directory -Path $Dist -Force | Out-Null
    Copy-Item -LiteralPath $Binary -Destination (Join-Path $Dist "FortnitePingTester.exe") -Force
    Write-Host "Portable app created: $(Join-Path $Dist 'FortnitePingTester.exe')"
}
finally {
    Pop-Location
}
