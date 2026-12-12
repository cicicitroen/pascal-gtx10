@echo off
setlocal
title larp - pack GTX10 (cartes GTX 10 / Pascal)
rem Lanceur du pack GTX10. A placer dans le dossier Larp (a cote de bin\).
rem Premier lancement : demande le dossier du jeu, le clavier (AZERTY / QWERTY) et la langue (FR / EN),
rem puis les garde dans config-gtx10.cmd (a modifier a la main ou a supprimer pour reposer les questions).
rem "precompile" en argument : compile seulement les pipelines deja vus puis quitte.
rem "dred" en argument : diagnostic de plantage GPU (log plus detaille, ~25 %% d'img/s en moins).
set "LARP_ROOT=%~dp0"
if "%LARP_ROOT:~-1%"=="\" set "LARP_ROOT=%LARP_ROOT:~0,-1%"
if not exist "%LARP_ROOT%\config-gtx10.cmd" call :configurer || exit /b 1
call "%LARP_ROOT%\config-gtx10.cmd"
rem Threads de compilation pendant l'attente au menu (premier lancement) ; en jeu, toujours 2 (voir plus bas).
if not defined GTX10_THREADS_MENU set "GTX10_THREADS_MENU=6"
set "LARP_GAME_EXE=%GTX10_JEU%\game_scarlett_master.exe"
if not exist "%LARP_GAME_EXE%" ( echo Jeu introuvable / game not found : "%LARP_GAME_EXE%" & echo Supprime config-gtx10.cmd et relance / delete config-gtx10.cmd and start again. & pause & exit /b 1 )
rem larp ne connait qu'une version de l'exe du jeu : un autre lanceur (taille de rendu...) a pu le modifier.
set "GTX10_EXE_OK="
for /f %%h in ('powershell.exe -NoProfile -Command "(Get-FileHash -LiteralPath $env:LARP_GAME_EXE -Algorithm SHA256).Hash"') do if /i "%%h"=="E95020B2FA4A721DB3DF59FDECF75621730AC559D8835252F6C3B658D5A08993" set "GTX10_EXE_OK=1"
if not defined GTX10_EXE_OK goto :mauvaisexe
if not exist "%LARP_ROOT%\bin\larp.exe" ( echo bin\larp.exe introuvable / not found : extraire larp puis le pack dans ce dossier / extract larp then the pack here. & pause & exit /b 1 )
if /i "%GTX10_LANGUE%"=="en" (
  echo First start: larp compiles about 60,000 pipelines for your card, counter at the top of the screen.
  echo This takes from 30 minutes to 2.5 hours, only once. Leave it alone, then press Enter at the profile screen.
) else (
  echo Premier lancement : larp compile environ 60 000 pipelines pour ta carte, compteur en haut de l'ecran.
  echo Compte de 30 minutes a 2 h 30, une seule fois. Laisse faire, puis Entree a l'ecran des profils.
)

rem Carte : une partie de son nom (GTX 10 par defaut ; "1080", "1070"... si deux cartes GTX 10).
set "LARP_ADAPTER=%GTX10_CARTE%"
rem Langue de larp (menu F10, panneau, messages) : fr ou en.
set "LARP_LANGUAGE=%GTX10_LANGUE%"
rem Clavier : controls-azerty.ini (ZQSD) ou controls-qwerty.ini (WASD).
set "LARP_CONTROLS=mnk"
set "LARP_CONTROLS_INI=%LARP_ROOT%\controls-%GTX10_CLAVIER%.ini"
set "LARP_PROMPTS=keys"
set "LARP_MOUSE_CAMERA=direct"
set "LARP_KEYBOARD_DRIVING=1"
set "LARP_VEHICLE_AUTO_CENTER=0"
set "LARP_DISPLAY_MODE=borderless"

rem Sortie 1920x1080 : jamais 1280x720 (le FSR4 du jeu exige 1920x1080 et le jeu plante).
set "LARP_RESOLUTION=1920x1080"
rem 34 programmes mesh les plus lourds ecartes (arbres, traces, leurs ombres restent).
set "LARP_LEAVE_OUT=731a39171b568298,0689ff63c4110813,0bd4d80ad23b106b,0f50af1be3633c5d,0f879447719307b5,1b452f915a65af31,1da5c48360826443,1fa93fcea4869fa8,21bd00836e1dfae5,2261729d62078bd2,2eae3bf926b79044,42b6510162772158,43f1eb1e02831859,45f081396c2c59ba,5611868d96681884,65f77591e75b781c,66516eaaae261850,89a622617919c92a,93b71ecaee341239,969b0dc13fe4d6a0,99f5de5ca3f68845,adc5c689b0552cc2,b70dfc8aaa0649f6,cf9a75aeef0b1088,d1851dbae229da40,d62bc405f614313a,d9b6b0349db3f236,e448056c76f7cba9,e4bb2bfc0f37588a,f607be37ee4fba77,f9c79a2d484bd75a,fca4fd326dbece4d,fcb7cd662bb7c0fb,ff2afa5e9a460ff0"
rem Upscaler FSR 3.1 d'AMD (bin\fsr) a la place du FSR4 du jeu (image noire). Echelle : F10 > Image > Upscaler mode.
set "LARP_FSR_PATH=%LARP_ROOT%\bin\fsr"
set "LARP_UPSCALER=fsr"
set "LARP_SHARPENING=0.5"
rem Runtime D3D12 : l'Agility SDK 1.620 du zip larp (bin\D3D12), indispensable sous Windows 10 (son runtime n'a pas les
rem barrieres "enhanced"). Le plantage "a host command list did not close" qu'il donnait venait de meshemu (listes non
rem accrochees : DispatchMesh partait au pilote), corrige dans le d3d12.dll du pack v1.1. LARP_AGILITY=0 reprend le
rem runtime de Windows (Windows 11 seulement).
set "LARP_AGILITY="
rem Sans ray tracing materiel : chaque rayon rate (pas de taches arc-en-ciel).
set "LARP_RT_MISS=1"
rem 3 programmes d'eclairage indirect qui parcourent des structures RT que rien ne construit (grain blanc en interieur).
set "LARP_SKIP_PIPELINES=f22a76fcb967ee59,b58eb3ca6ee46427,f607780aa8e502d0"
set "LARP_CACHE_DIR=%LARP_ROOT%\cache"
set "LARP_DATA_DIR=%LARP_ROOT%\data"
set "LARP_SHADER_REPLACE=%LARP_ROOT%\bin\shader-replace"
rem Panneau de performance (F9 le masque / le remet).
set "LARP_PERF_OVERLAY=1"
set "LARP_PERF_OVERLAY_CORNER=tr"
set "LARP_PANEL_CORNER=top-right"
set "LARP_PERF_OVERLAY_COMPACT=1"
rem En jeu, 2 threads de compilation : au-dela, le pilote des GTX 10 a plante (nvwgf2umx.dll).
rem Pendant l'attente au menu (premier lancement), GTX10_THREADS_MENU (6 ; 2 si ce premier lancement plante).
set "LARP_PRELOAD_THREADS=2"
set "LARP_PRELOAD_THREADS_MENU=%GTX10_THREADS_MENU%"
rem Un pipeline mesh neuf ne fige plus l'image : l'objet apparait quelques images plus tard.
set "LARP_ASYNC_MESH=20"
rem Reglages repris d'autres forks de larp et de PR de larp (VODKA, opex, larpcity/larp #3863, #595, #4576, #3859,
rem #2416, #2606, #3035), plus quatre reglages deja dans larp. Tous COUPES par defaut : GTX10_REPRISES=1 dans
rem config-gtx10.cmd les allume ensemble ; chacun se coupe a part (ex. LARP_DEFER_LISTS=0, LARP_WAIT_SPIN_US=0).
rem Sur une GTX 1080 Ti la carte est le plafond : aucun gain d'img/s prouve, aucun plantage vu avec, mais une charge
rem du processeur plus haute est a eclaircir (suspects : LARP_WAIT_SPIN_US, LARP_DEFER_LISTS).
if "%GTX10_REPRISES%"=="1" (
  if not defined LARP_DEFER_LISTS set "LARP_DEFER_LISTS=1"
  if not defined LARP_KEEP_EMPTY_HEAPS set "LARP_KEEP_EMPTY_HEAPS=1"
  if not defined LARP_TILES_BARRIER set "LARP_TILES_BARRIER=1"
  if not defined LARP_OPT_FEED_UNLOCKED set "LARP_OPT_FEED_UNLOCKED=1"
  if not defined LARP_ONE_LOCK_BIND set "LARP_ONE_LOCK_BIND=1"
  if not defined LARP_SCRATCH_REUSE set "LARP_SCRATCH_REUSE=1"
  if not defined LARP_MIPS_TRIM_ONCE set "LARP_MIPS_TRIM_ONCE=1"
  if not defined LARP_DESCRIPTOR_STRIPES set "LARP_DESCRIPTOR_STRIPES=1"
  if not defined LARP_TEXTURE_AT_CACHE set "LARP_TEXTURE_AT_CACHE=1"
  if not defined LARP_COPY_MEMO set "LARP_COPY_MEMO=1"
  if not defined LARP_WAIT_SPIN_US set "LARP_WAIT_SPIN_US=50"
)
rem Ombres lointaines du soleil (2 cascades sur 4), comme F10 > Ombres lointaines (un choix fait dans F10 passe avant,
rem garde dans settings.ini ; F10 > "defaut" rend la main au lanceur). Dans config-gtx10.cmd :
rem   GTX10_OMBRES vide (defaut) : completes, a chaque image ;
rem   GTX10_OMBRES=optimisees : redessinees une image sur 3, gelees avec l'atlas entre deux (aussi rapide que far,
rem     ombres gardees ; en ville, si le gel ne reconnait pas l'image, elles sont dessinees en entier, sans gain) ;
rem   GTX10_OMBRES=far : allegees, sans les objets mesh : +3 %% d'img/s, ombres plus courtes au loin.
set "LARP_SKIP_SHADOW_MESH=%GTX10_OMBRES%"
if /i "%GTX10_OMBRES%"=="optimisees" (
  set "LARP_SKIP_SHADOW_MESH="
  if not defined LARP_SHADOW_FAR_EVERY set "LARP_SHADOW_FAR_EVERY=3"
)
rem Rythme a la main, pour un essai : GTX10_OMBRES_RYTHME=2 ("3,keep=1" : a partir de la 2e cascade).
if defined GTX10_OMBRES_RYTHME set "LARP_SHADOW_FAR_EVERY=%GTX10_OMBRES_RYTHME%"
rem Avec un rythme, le gel suit l'atlas (sans lui, les ombres lointaines clignotent). LARP_SHADOW_FAR_FREEZE=0 le coupe.
if defined LARP_SHADOW_FAR_EVERY if not defined LARP_SHADOW_FAR_FREEZE set "LARP_SHADOW_FAR_FREEZE=1"
if /i "%~1"=="precompile" set "LARP_PRELOAD=1"
if /i "%~1"=="dred" set "LARP_D3D12_DRED=1"
rem Lumiere indirecte de substitution (sans RT materiel, les interieurs seraient noirs). Reglages en direct dans
rem ambient-live.txt (relu quand il change, sans relancer) : voir docs\REGLAGES.md.
set "LARP_AMBIENT=0.8"
set "LARP_AMBIENT_ASIDE=1"
set "LARP_AMBIENT_LIVE=%LARP_ROOT%\ambient-live.txt"
if not exist "%LARP_ROOT%\ambient-live.txt" copy /y "%LARP_ROOT%\ambient-live-defaut.txt" "%LARP_ROOT%\ambient-live.txt" >nul
rem Reglages graphiques conseilles pour une GTX 10, poses seulement s'il n'y a pas encore de settings.ini.
if not exist "%LARP_ROOT%\data\7952987A\settings.ini" (
  mkdir "%LARP_ROOT%\data\7952987A" 2>nul
  copy /y "%LARP_ROOT%\settings-gtx10.ini" "%LARP_ROOT%\data\7952987A\settings.ini" >nul
)
if not exist "%LARP_ROOT%\logs" mkdir "%LARP_ROOT%\logs"
rem Paires mesh vues aux parties precedentes converties en voie rapide "corner" (quelques secondes).
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%LARP_ROOT%\bin\meshemu-corner-maj.ps1"
pushd "%LARP_ROOT%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$log = Join-Path $env:LARP_ROOT ('logs\larp-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date)); Write-Host ('Log : ' + $log); & (Join-Path $env:LARP_ROOT 'bin\larp.exe') run $env:LARP_GAME_EXE --console series-s --execute 2>&1 | ForEach-Object -Begin { $w = New-Object IO.StreamWriter($log, $false, (New-Object Text.UTF8Encoding($false))); $w.AutoFlush = $true } -Process { $s = [string]$_; $w.WriteLine($s); $s } -End { $w.Close() }; exit $LASTEXITCODE"
set "RC=%ERRORLEVEL%"
popd
if not "%RC%"=="0" pause
exit /b %RC%

:mauvaisexe
echo.
if /i "%GTX10_LANGUE%"=="en" (
  echo This game_scarlett_master.exe is not the version larp knows: another tool, AMRIATO for instance, modified it.
  echo If a game_scarlett_master.exe.stock sits next to it, that one is the original.
  echo Use a game folder whose exe is the original, then delete config-gtx10.cmd and start again.
  echo Folder given: "%GTX10_JEU%"
) else (
  echo Ce game_scarlett_master.exe n'est pas la version que larp connait : un autre outil, AMRIATO par exemple, l'a modifie.
  echo S'il y a un game_scarlett_master.exe.stock a cote, c'est lui l'original.
  echo Utilise un dossier du jeu avec l'exe d'origine, puis supprime config-gtx10.cmd et relance.
  echo Dossier donne : "%GTX10_JEU%"
)
echo.
pause
exit /b 1

:configurer
echo.
echo  === Pack GTX10 : premiere configuration / first setup ===
echo.
choice /c FE /t 15 /d F /m "Langue / language : [F]rancais, [E]nglish (F dans 15 s / F in 15 s)"
if errorlevel 2 ( set "LANGUE=en" ) else ( set "LANGUE=fr" )
if "%LANGUE%"=="en" (
  set "Q_JEU=Game folder, the one with game_scarlett_master.exe - you can drag it here: "
  set "Q_RIEN=No folder given."
  set "Q_PAS=game_scarlett_master.exe not found in"
  set "Q_CLAVIER=Keyboard: [A]ZERTY, [Q]WERTY - QWERTY in 15 s"
  set "Q_DEF=Q"
  set "Q_FAIT=Setup saved in config-gtx10.cmd - delete it to answer again."
) else (
  set "Q_JEU=Dossier du jeu, celui qui contient game_scarlett_master.exe - tu peux le glisser ici : "
  set "Q_RIEN=Aucun dossier donne."
  set "Q_PAS=game_scarlett_master.exe introuvable dans"
  set "Q_CLAVIER=Clavier : [A]ZERTY, [Q]WERTY - AZERTY dans 15 s"
  set "Q_DEF=A"
  set "Q_FAIT=Configuration gardee dans config-gtx10.cmd - le supprimer pour reposer les questions."
)
echo.
set "JEU="
set /p "JEU=%Q_JEU%"
if not defined JEU ( echo %Q_RIEN% & pause & exit /b 1 )
set "JEU=%JEU:"=%"
if "%JEU:~-1%"=="\" set "JEU=%JEU:~0,-1%"
if not exist "%JEU%\game_scarlett_master.exe" ( echo %Q_PAS% "%JEU%" & pause & exit /b 1 )
echo.
choice /c AQ /t 15 /d %Q_DEF% /m "%Q_CLAVIER%"
if errorlevel 2 ( set "CLAVIER=qwerty" ) else ( set "CLAVIER=azerty" )
> "%LARP_ROOT%\config-gtx10.cmd" (
  echo rem Configuration du pack GTX10 ^(supprimer ce fichier pour reposer les questions^).
  echo set "GTX10_JEU=%JEU%"
  echo set "GTX10_CLAVIER=%CLAVIER%"
  echo set "GTX10_LANGUE=%LANGUE%"
  echo set "GTX10_CARTE=GTX 10"
  echo rem Threads de compilation au premier lancement : 2 si celui-ci plante / 2 if the first start crashes.
  echo set "GTX10_THREADS_MENU=6"
  echo rem Ombres lointaines du soleil : optimisees ^(une image sur 3, gelees^) ou far ^(sans les objets mesh^) / far sun shadows: optimisees ^(one frame in 3, frozen^) or far ^(without mesh objects^)
  echo set "GTX10_OMBRES="
  echo rem Reglages repris d'autres forks, coupes par defaut ^(voir Jouer-GTX10.cmd^) / settings from other forks, off by default: 1
  echo set "GTX10_REPRISES="
)
echo %Q_FAIT%
exit /b 0
