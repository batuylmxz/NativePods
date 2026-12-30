!macro NSIS_HOOK_POSTINSTALL
  MessageBox MB_YESNO "Noise controls need the MagicAAP driver.$\nIf you do not have it yet, open the official setup instructions?" /SD IDNO IDNO +2
  ExecShell "open" "https://help.magicpods.app/fun-magicaap-community/"
!macroend
