$a = Open-Chat 'firefox' $ff '#r=30'
foreach ($d in 0, 150, 400, 0, 150) { Round-Chat $a "CONTROL-US firefox r30 d$d" $d 50 $true }
Stop-Process -Id $a.Proc.Id -Force
