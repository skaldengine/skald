param([string]$Window, [string]$Name, [int]$Seconds = 60, [switch]$Look, [string]$Then)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$ui = [System.Windows.Automation.AutomationElement]
$children = [System.Windows.Automation.TreeScope]::Children
$below = [System.Windows.Automation.TreeScope]::Descendants
$any = [System.Windows.Automation.Condition]::TrueCondition
$invoke = [System.Windows.Automation.InvokePattern]::Pattern
$select = [System.Windows.Automation.SelectionItemPattern]::Pattern
$mouse = Add-Type -Name Mouse -Namespace Fresh -PassThru -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
[DllImport("user32.dll")] public static extern void mouse_event(uint what, uint x, uint y, uint more, UIntPtr extra);
'@
$end = (Get-Date).AddSeconds($Seconds)
$names = @()
$nap = 500
while ((Get-Date) -lt $end) {
    foreach ($w in $ui::RootElement.FindAll($children, $any)) {
        if ($w.Current.Name -notlike "*$Window*") { continue }
        $all = @($w.FindAll($below, $any))
        $names = $all | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique
        $hit = $all | Where-Object { $_.Current.Name -like "*$Name" } | Select-Object -First 1
        if (-not $hit) { continue }
        if ($Look) { "seen: $($hit.Current.Name)"; exit 0 }
        $way = $null
        if ($hit.TryGetCurrentPattern($invoke, [ref]$way)) {
            $did = "pressed"
        } elseif ($hit.TryGetCurrentPattern($select, [ref]$way)) {
            $did = "selected"
        } else {
            $box = $hit.Current.BoundingRectangle
            if ($box.IsEmpty -or $box.Width -lt 1) { continue }
            $did = "clicked"
        }
        "${did}: $($hit.Current.Name)"
        if ($did -eq "pressed") {
            $way.Invoke()
        } elseif ($did -eq "selected") {
            $way.Select()
        } else {
            $mouse::SetForegroundWindow([IntPtr]$w.Current.NativeWindowHandle) | Out-Null
            $mouse::SetCursorPos([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2)) | Out-Null
            Start-Sleep -Milliseconds 300
            $mouse::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
            Start-Sleep -Milliseconds 100
            $mouse::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
        }
        if (-not $Then) { exit 0 }
        $Name = $Then
        $Then = ""
        $Look = $true
        $nap = 100
        $end = (Get-Date).AddSeconds($Seconds)
        break
    }
    Start-Sleep -Milliseconds $nap
}
"not found: $Name. There is: $(($names | Select-Object -First 80) -join ' | ')"
exit 1
