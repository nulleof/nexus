param([Parameter(Mandatory)][string]$Path)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
internal static class FixtureWindow {
    [DllImport("user32.dll", SetLastError = true)]
    internal static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
    public static bool Accept(int dialog, int button) {
        return PostMessage(new IntPtr(dialog), 0x0111, new IntPtr(1), new IntPtr(button));
    }
}
'@

$desktop = [Windows.Automation.AutomationElement]::RootElement
$scope = [Windows.Automation.TreeScope]::Descendants
$dialogTitle = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::NameProperty, 'Select the generated ChatGPT file')
for ($i = 0; $i -lt 40; $i++) {
    $dialog = $desktop.FindFirst([Windows.Automation.TreeScope]::Children, $dialogTitle)
    if ($dialog) {
        $controls = $dialog.FindAll($scope, [Windows.Automation.Condition]::TrueCondition)
        $text = $controls | Where-Object {
            $_.Current.AutomationId -eq '1148' -and $_.Current.ClassName -eq 'Edit'
        } | Select-Object -First 1
        $open = $controls | Where-Object {
            $_.Current.AutomationId -eq '1' -and $_.Current.ClassName -eq 'Button'
        } | Select-Object -First 1
        if ($text -and $open) {
            $text.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue($Path)
            $invoke = $null
            if ($open.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$invoke)) {
                $invoke.Invoke()
            } elseif (![FixtureWindow]::Accept($dialog.Current.NativeWindowHandle, $open.Current.NativeWindowHandle)) {
                throw 'The fixture could not activate its native Open button.'
            }
            exit 0
        }
    }
    Start-Sleep -Milliseconds 250
}
throw 'The isolated CodexOrc file picker did not expose its file and Open controls.'
