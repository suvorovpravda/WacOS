# R&D-only: parse source; execute only the three reviewed guard functions.
# No installer execution, machine settings, program launch or network.
param([string]$Installer = (Join-Path $PSScriptRoot '../../instalador/instalar.ps1'))
$ErrorActionPreference='Stop'
$tokens=$null; $parseErrors=$null
$ast=[System.Management.Automation.Language.Parser]::ParseFile($Installer,[ref]$tokens,[ref]$parseErrors)
if($parseErrors.Count){throw 'Installer has PowerShell parse errors'}
$names=@('Get-WacOSVoiceMigrationState','Get-WacOSVoiceConfigState','Assert-WacOSVoiceMigrationReady')
foreach($name in $names){
    $found=@($ast.FindAll({param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -ceq $name},$true))
    if($found.Count -ne 1){throw "Expected exactly one guard function: $name"}
    . ([scriptblock]::Create($found[0].Extent.Text))
}
$source=$ast.Extent.Text
$calls=@($ast.FindAll({param($n) $n -is [System.Management.Automation.Language.CommandAst] -and $n.GetCommandName() -ceq 'Assert-WacOSVoiceMigrationReady'},$true))
if($calls.Count -ne 2){throw 'Expected two guard calls'}
$close=$source.IndexOf('$abertos = @(')
$copy=$source.IndexOf('New-Item -ItemType Directory -Force $dest')
if($close -lt 0 -or $copy -lt 0 -or $calls[0].Extent.StartOffset -ge $close -or $calls[1].Extent.StartOffset -ge $copy){throw 'Guard must precede closure and copying'}
'AST and guard order PASS'

$ErrorActionPreference='Stop'
$cases=@(
 @{Text='';Want='Legacy'},
 @{Text='unrelated=unknown';Want='Legacy'},
 @{Text='ilha_ia_ouvir=auto';Want='Legacy'},
 @{Text='ilha_ia_ouvir=whisper';Want='Legacy'},
 @{Text='ilha_ia_ouvir=groq';Want='Legacy'},
 @{Text='ilha_ia_ouvir=openai';Want='Legacy'},
 @{Text='ilha_ia_ouvir=gemini';Want='Legacy'},
 @{Text='ilha_ia_ouvir=windows';Want='Legacy'},
 @{Text='ilha_ia_ouvir=whisper_local';Want='Strict'},
 @{Text="ilha_ia_ouvir=whisper_local  ";Want='Strict'},
 @{Text=([string][char]0xFEFF+'ilha_ia_ouvir=whisper_local');Want='Strict'},
 @{Text="ilha_ia_ouvir=whisper_local"+[char]10+'ilha_ia_ouvir=auto';Want='Strict'},
 @{Text="ilha_ia_ouvir=auto"+[char]10+'ilha_ia_ouvir=whisper_local';Want='Strict'},
 @{Text="ilha_ia_ouvir=auto"+[char]10+'ilha_ia_ouvir=windows';Want='Unknown'},
 @{Text='ilha_ia_ouvir=unknown';Want='Unknown'},
 @{Text='ilha_ia_ouvir=';Want='Unknown'},
 @{Text='ilha_ia_ouvir';Want='Unknown'},
 @{Text='ILHA_IA_OUVIR=whisper_local';Want='Unknown'},
 @{Text=' ilha_ia_ouvir=whisper_local';Want='Unknown'},
 @{Text='#ilha_ia_ouvir=whisper_local';Want='Legacy'}
)
$fail=0
foreach($c in $cases){$got=Get-WacOSVoiceMigrationState $c.Text; if($got -cne $c.Want){$fail++}}
"CASES=$($cases.Count) FAILURES=$fail"
if($fail -ne 0){exit 1}

$ErrorActionPreference='Stop'
$missing=Join-Path ([IO.Path]::GetTempPath()) ("wacos-vox-preflight-"+[guid]::NewGuid().ToString()+".none")
if ((Get-WacOSVoiceConfigState $missing) -cne 'Legacy') {throw 'missing denied incorrectly'}
if ((Get-WacOSVoiceConfigState ([IO.Path]::GetTempPath())) -cne 'Unknown') {throw 'non-file not refused'}
$script:state='Legacy'
function Get-WacOSVoiceConfigState([string]$Path) { return $script:state }
Assert-WacOSVoiceMigrationReady @('synthetic-1','synthetic-2')
foreach($v in @('Strict','Unknown')) {
 $script:state=$v; $stopped=$false
 try { Assert-WacOSVoiceMigrationReady @('synthetic-1') } catch { $stopped=$true }
 if(-not $stopped){throw "Missing refusal"}
}
'ADAPTER=5/5'
