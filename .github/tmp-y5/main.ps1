if ($env:Y5 -eq 'ff') {
    $a = Open-Chat 'firefox' $ff "#r=30"
    foreach ($d in 0, 150, 400, 150, 60, 100, 200, 150) { Round-Chat $a "VN firefox r30 d$d" $d 50 $true }
    Stop-Process -Id $a.Proc.Id -Force; Start-Sleep 1
    $r = 0; $list = 0, 10, 20, 40, 60, 100, 0, 10, 20, 40, 60, 100
} else { $r = 30; $list = 0, 6, 12, 18, 24, 30, 36, 44, 52, 60, 80, 0, 6, 12, 18, 24, 30 }
$a = Open-Chat 'msedge' $edge "#r=$r"
foreach ($d in $list) { Round-Chat $a "VN edge r$r d$d" $d 12 $false }
$script:tail = ' '
foreach ($d in $list) { Round-Chat $a "VN edge cach r$r d$d" $d 12 $false }
$script:tail = ''
Stop-Process -Id $a.Proc.Id -Force; Start-Sleep 1
if ($env:Y5 -ne 'ff') { $a = Open-Chat 'msedge' $edge "#r=100"; foreach ($d in 0, 6, 12, 18, 24, 0, 6, 12, 18, 150, 200) { Round-Chat $a "VN edge r100 d$d" $d 12 $false } }
