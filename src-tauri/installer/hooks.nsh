; Defined in English.nsh.
!define MUI_CUSTOMFUNCTION_GUIINIT StiqKeepByDefault

; Tauri leaves the installer's own company name blank.
VIAddVersionKey "CompanyName" "Stiq"

; Versions before 0.2.2 and 1.1.1 were installed as "stiq". Windows treats both names as the same, so
; this only fixes the capital letter on shortcuts that are already there.
!macro NSIS_HOOK_POSTINSTALL
  Rename "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  Rename "$DESKTOP\${PRODUCTNAME}.lnk" "$DESKTOP\${PRODUCTNAME}.lnk"
  ClearErrors
!macroend
