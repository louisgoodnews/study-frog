# Windows driver for the int8 vs fp32 Whisper small batch (replaces sherpa_bench.py, which is Linux-only:
# os.getloadavg and os.wait4). Same clip=/run= output format, so tools/speech-spike/wer.py reads it unchanged.
# Interleaved: for each run i, de and en, int8 then fp32. Each run is a fresh process, 3 clips per call.
$ErrorActionPreference = "Stop"
$S = "C:\Users\LOUISG~1\AppData\Local\Temp\claude\a9aff4030e95e179\fb9b573a-5947-567f-a1b3-317f98009898\scratchpad\whisper-int8"
$bin = "$S\runtime\sherpa-onnx-v2.0.3-win-x64-shared-MD-Release\bin\sherpa-onnx-offline.exe"
$manifest = Get-Content "C:\Users\LouisGoodnews\Documents\study-frog\.claude\worktrees\agent-a46ca704708f7c081\docs\benchmarks\speech-spike-2026-11-30\clips-manifest.json" -Raw | ConvertFrom-Json
$threads = 4
$runs = 5
$outRoot = "$S\raw"
$precs = @{
  int8 = @{ dir = "$S\model"; enc = "small-encoder.int8.onnx"; dec = "small-decoder.int8.onnx" }
  fp32 = @{ dir = "$S\model-fp32"; enc = "small-encoder.onnx"; dec = "small-decoder.onnx" }
}
$keys = @{ de = "de_de"; en = "en_us" }

function Get-CpuState {
  $load = (Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average
  $before = @{}
  foreach ($p in Get-Process) { $before[$p.Id] = $p.TotalProcessorTime.TotalSeconds }
  Start-Sleep -Seconds 2
  $busy = 0
  foreach ($p in Get-Process) {
    if ($before.ContainsKey($p.Id)) {
      $pct = ($p.TotalProcessorTime.TotalSeconds - $before[$p.Id]) / 2.0 * 100
      if ($pct -gt 10) { $busy++ }
    }
  }
  return @{ load = [double]$load; busy = $busy }
}

function Invoke-Run($prec, $lang, $i) {
  $cfg = $precs[$prec]
  $names = @($manifest.($keys[$lang]) | ForEach-Object { $_.file })
  $files = $names | ForEach-Object { "$S\clips\$_" }
  $argList = @(
    "--whisper-encoder=$($cfg.dir)\$($cfg.enc)",
    "--whisper-decoder=$($cfg.dir)\$($cfg.dec)",
    "--tokens=$($cfg.dir)\small-tokens.txt",
    "--whisper-language=$lang", "--whisper-task=transcribe", "--num-threads=$threads"
  ) + $files
  $st = Get-CpuState
  $psi = New-Object Diagnostics.ProcessStartInfo
  $psi.FileName = $bin
  $psi.Arguments = ($argList | ForEach-Object { if ($_ -match ' ') { '"' + $_ + '"' } else { $_ } }) -join ' '
  $psi.UseShellExecute = $false
  $psi.RedirectStandardOutput = $true
  $psi.RedirectStandardError = $true
  $psi.CreateNoWindow = $true
  $p = [Diagnostics.Process]::Start($psi)
  $errTask = $p.StandardError.ReadToEndAsync()
  $outText = $p.StandardOutput.ReadToEnd()
  $p.WaitForExit()
  $errText = $errTask.Result
  $peakKib = [math]::Round($p.PeakWorkingSet64 / 1024)
  $code = $p.ExitCode
  $text = $outText + "`n" + $errText
  if ($code -ne 0) { throw "sherpa-onnx exited $code for $prec $lang run $i" }
  $proc = [regex]::Match($text, 'Elapsed seconds: ([\d.]+) s').Groups[1].Value
  $audio = [regex]::Match($text, 'Real time factor \(RTF\): [\d.]+ / ([\d.]+)').Groups[1].Value
  $load_s = [regex]::Match($text, 'recognizer created in ([\d.]+) s').Groups[1].Value
  $jsonLines = @($text -split "`r?`n" | Where-Object { $_.StartsWith('{"lang"') })
  if (-not $proc -or -not $audio -or $jsonLines.Count -ne $names.Count) { throw "unexpected output for $prec $lang run $i" }
  $dir = "$outRoot\$prec"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  $rtf = [double]$proc / [double]$audio
  $lines = @("# cpu_load_pct_before=$([math]::Round($st.load,1)) busy_processes_over_10pct_before=$($st.busy) quiet_wait_s=0 threads=$threads exit=$code (Windows; 1-minute loadavg not available)")
  for ($k = 0; $k -lt $names.Count; $k++) {
    $t = ($jsonLines[$k] | ConvertFrom-Json).text
    $lines += "clip=$($names[$k]) text=$t"
  }
  $lines += "run=lang:$lang clips:$($names.Count) audio_s=$audio proc_s=$proc rtf=$($rtf.ToString('0.0000', [Globalization.CultureInfo]::InvariantCulture)) load_s=$load_s peak_rss_kib=$peakKib threads=$threads"
  [IO.File]::WriteAllLines("$dir\$lang-run$i.txt", [string[]]$lines, (New-Object Text.UTF8Encoding $false))
  "{0} {1} run {2}: cpu={3} busy={4} proc_s={5} audio_s={6} rtf={7:N4} peakMB={8:N0}" -f $prec, $lang, $i, [math]::Round($st.load,1), $st.busy, $proc, $audio, $rtf, ($peakKib/1024)
}

for ($i = 1; $i -le $runs; $i++) {
  foreach ($lang in "de", "en") {
    foreach ($prec in "int8", "fp32") {
      Invoke-Run $prec $lang $i
    }
  }
}
"DONE"
