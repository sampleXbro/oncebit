# Installs oncebit for your account from its GitHub release, in Windows PowerShell 5.1 or PowerShell 7:
#   irm https://github.com/sampleXbro/oncebit/releases/latest/download/install.ps1 | iex
# With an option:
#   & ([scriptblock]::Create((irm https://github.com/sampleXbro/oncebit/releases/latest/download/install.ps1))) -AddToPath
# It needs no administrator rights. Each option can also be a variable, because "iex" takes none:
#   -Version     ONCEBIT_VERSION      a version such as 0.5.0 instead of the newest one
#   -InstallDir  ONCEBIT_INSTALL_DIR  a folder instead of %LOCALAPPDATA%\Programs\oncebit
#   -BaseUrl     ONCEBIT_BASE_URL     another place with the files of the releases, for a mirror or a test
#   -AddToPath                        adds the folder to the PATH of your account
param(
    [string]$Version = $env:ONCEBIT_VERSION,
    [string]$InstallDir = $env:ONCEBIT_INSTALL_DIR,
    [string]$BaseUrl = $env:ONCEBIT_BASE_URL,
    [switch]$AddToPath
)

# All work is in functions and starts in the last line, so a cut download does nothing.
# Errors are thrown, because "exit" would close the window of a person who used "iex".

function Get-OncebitFile([string]$Url, [string]$File) {
    try {
        Invoke-WebRequest -Uri $Url -OutFile $File -UseBasicParsing
    } catch {
        throw "oncebit: Cannot download $Url. $($_.Exception.Message)"
    }
}

function Add-OncebitPath([string]$Folder) {
    # The usual .NET call would replace each %NAME% in the PATH by its value of today, so this one uses the registry.
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    try {
        $old = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $entries = @($old -split ';' | Where-Object { $_ })
        if ($entries -notcontains $Folder) {
            $key.SetValue('Path', (($entries + $Folder) -join ';'), [Microsoft.Win32.RegistryValueKind]::ExpandString)
        }
    } finally {
        $key.Close()
    }
    # Removing a variable that never was there tells the open programs about the change.
    [Environment]::SetEnvironmentVariable('ONCEBIT_PATH_CHANGED', [NullString]::Value, 'User')
    $env:Path = "$env:Path;$Folder"
}

function Install-Oncebit([string]$Version, [string]$InstallDir, [string]$BaseUrl, [bool]$AddToPath) {
    $ErrorActionPreference = 'Stop'
    # The progress bar makes a download in Windows PowerShell many times slower.
    $ProgressPreference = 'SilentlyContinue'
    $repository = 'https://github.com/sampleXbro/oncebit'

    if (-not $BaseUrl) { $BaseUrl = "$repository/releases" }
    if ($BaseUrl -notmatch '^(https://|http://127\.0\.0\.1:)') { throw 'oncebit: The base address must start with https://' }
    $Version = $Version -replace '^v', ''
    if ($Version -and $Version -notmatch '^[0-9A-Za-z][0-9A-Za-z.+-]*$') { throw "oncebit: This is not a version: $Version" }
    if (-not $InstallDir) { $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\oncebit' }
    $InstallDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($InstallDir).TrimEnd('\')

    # A program that Windows translates for another processor sees that processor in its variables. The registry has the real one.
    $cpu = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment').PROCESSOR_ARCHITECTURE
    switch ($cpu) {
        'AMD64' { $target = 'x86_64-pc-windows-msvc' }
        'ARM64' { $target = 'aarch64-pc-windows-msvc' }
        default { throw "oncebit: There is no ready program for $cpu. With Rust: cargo install --locked --git $repository" }
    }
    # Windows PowerShell starts without TLS 1.2 on older systems.
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $work = Join-Path ([IO.Path]::GetTempPath()) ('oncebit-' + [guid]::NewGuid())
    $new = Join-Path $InstallDir ('oncebit-new-' + [guid]::NewGuid() + '.exe')
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        # The list of checksums also tells the version of the newest release.
        $list = if ($Version) { "$BaseUrl/download/v$Version" } else { "$BaseUrl/latest/download" }
        Get-OncebitFile "$list/SHA256SUMS" "$work\SHA256SUMS"
        $wanted = $null
        foreach ($line in Get-Content -LiteralPath "$work\SHA256SUMS") {
            if ($line -match "^([0-9a-f]{64})  oncebit-([0-9A-Za-z.+-]+)-$target\.zip$") {
                $wanted = $Matches[1]
                $Version = $Matches[2]
                break
            }
        }
        if (-not $wanted) { throw "oncebit: This release has no program for $target." }
        $name = "oncebit-$Version-$target"

        Write-Host "Downloading oncebit $Version for $target"
        Get-OncebitFile "$BaseUrl/download/v$Version/$name.zip" "$work\archive.zip"
        $actual = (Get-FileHash -LiteralPath "$work\archive.zip" -Algorithm SHA256 -ErrorAction Stop).Hash
        if ($actual -ne $wanted) {
            throw "oncebit: The checksum of $name.zip is wrong. Nothing was installed. Wanted $wanted, got $($actual.ToLower())."
        }
        try {
            Expand-Archive -LiteralPath "$work\archive.zip" -DestinationPath $work -ErrorAction Stop
        } catch {
            throw "oncebit: Cannot unpack $name.zip. $($_.Exception.Message)"
        }

        New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
        Copy-Item -LiteralPath "$work\$name\oncebit.exe" -Destination $new
        $says = & $new --version
        if ($LASTEXITCODE -ne 0) { throw 'oncebit: The program does not start on this computer. Nothing was changed.' }
        if ($says -ne $Version) { throw "oncebit: The program says it is version $says, not $Version. Nothing was changed." }

        # Windows does not overwrite a program that runs, but it can rename one. The next install removes the renamed file.
        $program = Join-Path $InstallDir 'oncebit.exe'
        $old = Join-Path $InstallDir ('oncebit-old-' + [guid]::NewGuid() + '.exe')
        $replaces = Test-Path -LiteralPath $program
        if ($replaces) { Move-Item -LiteralPath $program -Destination $old }
        try {
            Move-Item -LiteralPath $new -Destination $program
        } catch {
            if ($replaces) { Move-Item -LiteralPath $old -Destination $program }
            throw
        }
        Get-ChildItem -LiteralPath $InstallDir -Filter 'oncebit-old-*.exe' | Remove-Item -Force -ErrorAction SilentlyContinue
        Write-Host "Installed $program"
    } finally {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $new -Force -ErrorAction SilentlyContinue
    }

    if (($env:Path -split ';' | ForEach-Object { $_.TrimEnd('\') }) -notcontains $InstallDir) {
        if ($AddToPath) {
            Add-OncebitPath $InstallDir
            Write-Host 'Added its folder to your PATH. Open a new terminal to use it everywhere.'
        } else {
            Write-Host 'Its folder is not on your PATH. This command adds it:'
            # It must lead to this folder and version, not to a second program.
            $options = "-InstallDir '$($InstallDir.Replace("'", "''"))' -Version $Version -AddToPath"
            Write-Host "  & ([scriptblock]::Create((irm $repository/releases/latest/download/install.ps1))) $options"
        }
    }
    Write-Host 'Start in the top folder of a project: oncebit init'
}

Install-Oncebit $Version $InstallDir $BaseUrl $AddToPath.IsPresent
