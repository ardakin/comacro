; ViGEmBus yoksa paketteki resmi yükleyiciyi çalıştırmayı önerir.
; Yükleyici derlemeden önce scripts/fetch-vigem.ps1 ile indirilir.
!if /FileExists "${__FILEDIR__}\ViGEmBus_Setup.exe"
  ; Makro içinde __FILEDIR__ kancayı çağıran betiği gösterir; yolu burada sabitle.
  !define VIGEM_SRC "${__FILEDIR__}\ViGEmBus_Setup.exe"
!endif

; Kaldırmadan önce HidHide ile gizli kalmış kumandayı geri getir.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\comacro.exe" --restore'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !ifdef VIGEM_SRC
    ClearErrors
    ReadRegDWORD $0 HKLM "SYSTEM\CurrentControlSet\Services\ViGEmBus" "Start"
    ${If} ${Errors}
      MessageBox MB_YESNO|MB_ICONQUESTION "comacro needs the ViGEmBus driver (virtual controller). Install it now?$\r$\n$\r$\ncomacro için ViGEmBus sürücüsü (sanal kumanda) gerekli. Şimdi kurulsun mu?" /SD IDNO IDNO vigem_done
      File "/oname=$PLUGINSDIR\ViGEmBus_Setup.exe" "${VIGEM_SRC}"
      ; Yükleyici yönetici izni ister; ShellExec UAC penceresini açar.
      ExecShellWait "open" "$PLUGINSDIR\ViGEmBus_Setup.exe"
      vigem_done:
    ${EndIf}
  !endif
!macroend
