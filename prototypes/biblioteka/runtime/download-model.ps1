param(
    [Parameter(Mandatory=$true)][string]$Directory,
    [ValidateSet('gemma4-12b','qwen3-vl-8b')][string]$Model = 'gemma4-12b'
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$catalog = @{
    'gemma4-12b' = @{
        repo = 'ggml-org/gemma-4-12B-it-GGUF'
        revision = '501d13dba70e3c02b1b12c78fd9e6b08ad413960'
        files = [ordered]@{
            'gemma-4-12B-it-Q4_0.gguf' = @{
                size = 7219673216L
                sha256 = '3712b9bd32cae83a22f67ee7a4466d8d7a4f21646ac8a07d19bf9418e8767a70'
            }
            'mmproj-gemma-4-12B-it-Q8_0.gguf' = @{
                size = 158987648L
                sha256 = '6b1088334bda27d7f293dcf426c0efaf1f1f20b65415ea354b695dbed9a0d65d'
            }
        }
    }
    'qwen3-vl-8b' = @{
        repo = 'Qwen/Qwen3-VL-8B-Instruct-GGUF'
        revision = 'f982a07559d4a2f6c8744d840bf6fccab30eea96'
        files = [ordered]@{
            'Qwen3VL-8B-Instruct-Q4_K_M.gguf' = @{
                size = 5027784800L
                sha256 = '67d1659bfe71b89d50b45a4ad1a9e5b997e5bb16ce5da66a6a6167abd569e9e2'
            }
            'mmproj-Qwen3VL-8B-Instruct-Q8_0.gguf' = @{
                size = 752289728L
                sha256 = 'c6ba85508d82f42590e6eb77d5340369ab6fecf107a7561d809523d8aa5f3bfd'
            }
        }
    }
}
$selected = $catalog[$Model]
function Add-ModelRange($Url, $Partial, [long]$Offset, [long]$End, [long]$Total) {
    $chunk = "$Partial.chunk"
    $length = $End - $Offset + 1
    try {
        for ($attempt = 1; $attempt -le 5; $attempt++) {
            # A fresh redirect prevents reusing a signed CDN link for a different range.
            $rangeUrl = "$Url&offset=$Offset&end=$End&attempt=$attempt"
            $response = & curl.exe -fsSL --connect-timeout 20 --speed-limit 1024 --speed-time 90 --max-time 300 --range "$Offset-$End" --max-filesize $length -o $chunk -w '%{http_code} %header{content-range}' $rangeUrl
            if ($LASTEXITCODE -eq 0 -and $response -eq "206 bytes $Offset-$End/$Total" -and (Get-Item -LiteralPath $chunk).Length -eq $length) {
                $output = [IO.File]::Open($Partial, 'OpenOrCreate', 'Write', 'Read')
                try {
                    if ($output.Length -ne $Offset) { throw 'Plik czesciowy zostal zmieniony.' }
                    $output.Position = $Offset
                    $inputFile = [IO.File]::OpenRead($chunk)
                    try { $inputFile.CopyTo($output) } finally { $inputFile.Dispose() }
                } finally { $output.Dispose() }
                return
            }
            if ($attempt -lt 5) { Start-Sleep -Seconds $attempt }
        }
        throw "Transfer przerwany. Zachowano $Offset z $Total bajtow. Kliknij Pobierz model, aby wznowic."
    } finally { if ([IO.File]::Exists($chunk)) { [IO.File]::Delete($chunk) } }
}
$lock = $null
$lockPath = Join-Path $Directory "download-$Model.lock"
try {
    [IO.Directory]::CreateDirectory($Directory) | Out-Null
    try {
        $lock = [IO.File]::Open($lockPath, 'OpenOrCreate', 'ReadWrite', 'None')
    } catch [IO.IOException] {
        throw 'Pobieranie tego modelu już trwa w tle.'
    }
    foreach ($name in $selected.files.Keys) {
        $info = $selected.files[$name]
        $dest = Join-Path $Directory $name
        if ((Test-Path -LiteralPath $dest) -and (Get-FileHash -LiteralPath $dest).Hash -eq $info.sha256) { continue }
        $partial = "$dest.part"
        $url = "https://huggingface.co/$($selected.repo)/resolve/$($selected.revision)/${name}?download=true"
        $size = [long]$info.size
        $offset = if ([IO.File]::Exists($partial)) { (Get-Item -LiteralPath $partial).Length } else { 0L }
        if ($offset -gt $size) {
            Remove-Item -LiteralPath $partial
            $offset = 0L
        }
        while ($offset -lt $size) {
            $end = [Math]::Min([long]$size, [long]$offset + 8MB) - 1
            Add-ModelRange $url $partial $offset $end $size
            $offset = $end + 1
        }
        if ((Get-FileHash -LiteralPath $partial).Hash -ne $info.sha256) {
            Remove-Item -LiteralPath $partial
            throw "Niepoprawna suma SHA-256: $name"
        }
        Move-Item -LiteralPath $partial -Destination $dest -Force
    }
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
} finally {
    if ($lock) {
        $lock.Dispose()
        Remove-Item -LiteralPath $lockPath -ErrorAction SilentlyContinue
    }
}
