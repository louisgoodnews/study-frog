# Peak-memory pass: same binary, clips and argument order as run-batch.ps1; 5 runs per (precision, language), interleaved.
# Peak = max of WorkingSet64 polled every 100 ms, and PeakWorkingSet64 read at exit (both logged).
$ErrorActionPreference = "Stop"
$S = "C:\Users\LOUISG~1\AppData\Local\Temp\claude\a9aff4030e95e179\fb9b573a-5947-567f-a1b3-317f98009898\scratchpad\whisper-int8"
$bin = "$S\runtime\sherpa-onnx-v2.0.3-win-x64-shared-MD-Release\bin\sherpa-onnx-offline.exe"
$manifest = Get-Content "C:\Users\LouisGoodnews\Documents\study-frog\.claude\worktrees\agent-a46ca704708f7c081\docs\benchmarks\speech-spike-2026-11-30\clips-manifest.json" -Raw | ConvertFrom-Json
$precs = @{
  int8 = @{ dir = "$S\model"; enc = "small-encoder.int8.onnx"; dec = "small-decoder.int8.onnx" }
  fp32 = @{ dir = "$S\model-fp32"; enc = "small-encoder.onnx"; dec = "small-decoder.onnx" }
}
$keys = @{ de = "de_de"; en = "en_us" }
$log = "$S\memory-log.txt"
Set-Content -Path $log -Value "prec lang run peak_poll_MB peak_api_MB" -Encoding UTF8
for ($i = 1; $i -le 5; $i++) {
  foreach ($lang in "de", "en") {
    foreach ($prec in "int8", "fp32") {
      $cfg = $precs[$prec]
      $names = @($manifest.($keys[$lang]) | ForEach-Object { $_.file })
      $argList = @("--whisper-encoder=$($cfg.dir)\$($cfg.enc)", "--whisper-decoder=$($cfg.dir)\$($cfg.dec)", "--tokens=$($cfg.dir)\small-tokens.txt", "--whisper-language=$lang", "--whisper-task=transcribe", "--num-threads=4") + ($names | ForEach-Object { "$S\clips\$_" })
      $psi = New-Object Diagnostics.ProcessStartInfo
      $psi.FileName = $bin
      $psi.Arguments = $argList -join ' '
      $psi.UseShellExecute = $false
      $psi.RedirectStandardOutput = $true
      $psi.RedirectStandardError = $true
      $psi.CreateNoWindow = $true
      $p = [Diagnostics.Process]::Start($psi)
      $errTask = $p.StandardError.ReadToEndAsync()
      $outTask = $p.StandardOutput.ReadToEndAsync()
      $poll = 0L
      while (-not $p.HasExited) {
        try { $p.Refresh(); if ($p.WorkingSet64 -gt $poll) { $poll = $p.WorkingSet64 } } catch {}
        Start-Sleep -Milliseconds 100
      }
      $p.WaitForExit()
      $api = 0L
      try { $api = $p.PeakWorkingSet64 } catch {}
      $line = "{0} {1} {2} {3:N1} {4:N1}" -f $prec, $lang, $i, ($poll / 1MB), ($api / 1MB)
      Add-Content -Path $log -Value $line -Encoding UTF8
      $line
    }
  }
}
"DONE"
