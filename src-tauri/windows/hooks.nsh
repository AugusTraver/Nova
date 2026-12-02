; Ganchos del instalador NSIS de Nova (v0.9). Tauri los mete en su plantilla.
;
; Lo que ya hace la plantilla de Tauri y no se repite acá:
; - instalar para tu usuario, sin pedir administrador (installMode currentUser);
; - el acceso directo del menú Inicio con el AppUserModelID de Nova
;   (com.augustraver.nova), que hace que los avisos digan "Nova";
; - al desinstalar (no al actualizar): sacar "Nova" de HKCU\...\Run y, si
;   tildaste "borrar datos", borrar %APPDATA% y %LOCALAPPDATA%\com.augustraver.nova.
;
; $UpdateMode vale 1 cuando se instala una versión nueva encima: ahí no se
; borra nada.

!macro NSIS_HOOK_PREUNINSTALL
  ; Las keys del llavero no están en esas carpetas: si tildaste "borrar
  ; datos", Nova las borra antes de que se borre el programa.
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --borrar-llavero'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; La marca del Administrador de tareas (pestaña Inicio), si la había.
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Nova"
  ${EndIf}
!macroend
