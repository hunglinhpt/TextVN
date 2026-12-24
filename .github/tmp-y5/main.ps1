if ($env:Y5 -eq 'ff') {
    foreach ($r in 30, 0) { $a = Open-Chat 'firefox' $ff "#r=$r"
        foreach ($d in 0, 150, 400, 0, 150) { Round-Chat $a "VN firefox r$r d$d" $d 50 $true }
        Stop-Process -Id $a.Proc.Id -Force; Start-Sleep 1 }
} else {
    foreach ($r in 30, 100) { $a = Open-Chat 'msedge' $edge "#r=$r"
        for ($rep = 0; $rep -lt 2; $rep++) { for ($d = 0; $d -le ($r + 50); $d += 8) { Round-Chat $a "VN edge r$r d$d #$rep" $d 12 $false } }
        Stop-Process -Id $a.Proc.Id -Force; Start-Sleep 1 }
}
