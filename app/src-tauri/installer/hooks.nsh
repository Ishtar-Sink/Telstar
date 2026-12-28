; Antes de trocar ou apagar arquivos, pede que o Telstar saia pelo caminho normal: é o vigia que
; devolve o som às caixas, e derrubá-lo deixaria o Windows tocando num cabo mudo.
!macro QUIT_TELSTAR
  ${If} ${FileExists} "$INSTDIR\telstar-guardian.exe"
    ExecWait '"$INSTDIR\telstar.exe" --quit'
    StrCpy $R1 0
    ${Do}
      ; O Windows só deixa abrir o arquivo para escrita quando o vigia terminou.
      ClearErrors
      FileOpen $R2 "$INSTDIR\telstar-guardian.exe" a
      ${IfNot} ${Errors}
        FileClose $R2
        ${ExitDo}
      ${EndIf}
      IntOp $R1 $R1 + 1
      ${If} $R1 >= 60
        MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "O Telstar ainda está aberto. Clique com o botão direito no ícone dele, ao lado do relógio, e escolha Sair." /SD IDCANCEL IDRETRY +2
        Abort
        StrCpy $R1 0
      ${EndIf}
      Sleep 250
    ${Loop}
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro QUIT_TELSTAR
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro QUIT_TELSTAR
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Telstar"
!macroend
