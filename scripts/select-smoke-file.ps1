param([Parameter(Mandatory)][string]$Path)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$desktop = [Windows.Automation.AutomationElement]::RootElement
$scope = [Windows.Automation.TreeScope]::Descendants
$dialogTitle = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::NameProperty, 'Select the generated ChatGPT file')
$fileId = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::AutomationIdProperty, '1148')
$openId = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::AutomationIdProperty, '1')
$editable = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Edit)
$fileEdit = [Windows.Automation.AndCondition]::new($fileId, $editable)
for ($i = 0; $i -lt 40; $i++) {
    $dialog = $desktop.FindFirst([Windows.Automation.TreeScope]::Children, $dialogTitle)
    if ($dialog) {
        $text = $dialog.FindFirst($scope, $fileEdit)
        $open = $dialog.FindFirst($scope, $openId)
        if ($text -and $open) {
            $text.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue($Path)
            $open.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
            exit 0
        }
    }
    Start-Sleep -Milliseconds 250
}
throw 'The isolated CodexOrc file picker did not expose its file and Open controls.'
