; Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
!define APPNAME "LibrePix"
!define VERSION "1.0.0"
Name "${APPNAME}"
OutFile "../../dist/librepix-1.0.0-windows-x86_64-setup.exe"
InstallDir "$PROGRAMFILES64\LibrePix"
RequestExecutionLevel admin
Icon "../../assets/brand/librepix-icon.ico"
UninstallIcon "../../assets/brand/librepix-icon.ico"

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "../../dist/librepix.exe"
  File "../../assets/brand/librepix-icon.ico"
  File "../../README.md"
  File "../../LICENSE"
  File "../../THIRD_PARTY_NOTICES.md"
  CreateDirectory "$SMPROGRAMS\LibrePix"
  CreateShortCut "$SMPROGRAMS\LibrePix\LibrePix.lnk" "$INSTDIR\librepix.exe" "" "$INSTDIR\librepix-icon.ico"
  CreateShortCut "$DESKTOP\LibrePix.lnk" "$INSTDIR\librepix.exe" "" "$INSTDIR\librepix-icon.ico"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\LibrePix.lnk"
  Delete "$SMPROGRAMS\LibrePix\LibrePix.lnk"
  RMDir "$SMPROGRAMS\LibrePix"
  Delete "$INSTDIR\librepix.exe"
  Delete "$INSTDIR\librepix-icon.ico"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
