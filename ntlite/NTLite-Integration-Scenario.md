# Сценарій інтеграції RustWinShell у Windows 10 LTSC через NTLite

## 1. Підготовка джерела розгортання перед NTLite
1. Зберіть актуальні бінарники та конфігурацію (`rust_win_shell.exe`, `rust_game_boost.exe`, `fonts\ui.ttf`, `config.json`, `widgets.json`, `wallpaper.jpg`, `Apps\`) через `Build-And-Stage-RustOS-v2.ps1`.
2. Перевірте, що в каталозі `Apps\` або у вашій папці бібліотеки лежать потрібні інсталятори (`rustwtm*`, `rusfiles*` та інсталятор бібліотеки за потреби).
3. Переконайтеся, що поруч лежать підсилені скрипти `Install-RustWinShell-Auto.ps1` та `Invoke-RustOS-NTLite-PostSetup.ps1`.

## 2. Крок у NTLite: Файли (Files)
* Додайте вміст каталогу підготовки у цільовий шлях образу: **`C:\RustOS`**.
* Переконайтеся, що в образ потрапили:
  * `C:\RustOS\rust_win_shell.exe`
  * `C:\RustOS\rust_game_boost.exe`
  * `C:\RustOS\fonts\ui.ttf`
  * `C:\RustOS\config.json`
  * `C:\RustOS\widgets.json`
  * `C:\RustOS\wallpaper.jpg` (за наявності)
  * `C:\RustOS\Apps\*`
  * `C:\RustOS\Scripts\Install-RustWinShell-Auto.ps1`
  * `C:\RustOS\Scripts\Invoke-RustOS-NTLite-PostSetup.ps1`
  * `C:\RustOS\Scripts\Run-RustOS-NTLite.cmd`

## 3. Крок у NTLite: Пост-установка (Post-Setup)
1. Відкрийте вкладку **Post-Setup** -> **Machine** (щоб виконати підготовку файлів і тиху установку програм/бібліотеки під час завершення інсталяції Windows).
2. Додайте команду запуску:
   * **File / Command:** `C:\RustOS\Scripts\Run-RustOS-NTLite.cmd`
   * **Parameters (приклад):** `-PayloadRoot "C:\RustOS" -SetWinlogonShell`
   *(Якщо спочатку хочете перевірити встановлення бібліотеки та програм без зміни оболонки при першому вході, пропустіть `-SetWinlogonShell` і ввімкніть його після перевірки.)*

## 4. Крок у NTLite: Реєстр (Registry) — за потреби
* Якщо хочете задати `Winlogon\Shell` через гілку реєстру в NTLite, імпортуйте `RustWinShell_Winlogon_Shell_Optional.reg` (або додайте параметр `Shell = C:\RustOS\rust_win_shell.exe` у `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon`).

## 5. Тестування образу на віртуальній машині зі Snapshot
1. Створіть **Snapshot** віртуальної машини перед першим завантаженням зібраного ISO/WIM.
2. Завантажте систему та перевірте лог `C:\RustOS\Scripts\ntlite-postsetup.log`.
3. Перевірте роботу плоского інтерфейсу, віджетів, `BOOST` та встановлених програм (`rustwtm`, `rusfiles`, бібліотека).
4. За потреби повернення до `explorer.exe` використайте `Revert-To-Explorer-v2.ps1 -RestartShellProcesses -CleanBoostFlag` або вихід через меню **«Живлення -> Explorer і вихід»**.

## 6. Альтернатива без NTLite: збірка ISO скриптом (DISM + oscdimg)
Потрібні: оригінальний ISO Windows 10 LTSC (з `sources\install.wim`), Windows ADK (Deployment Tools), PowerShell від адміністратора.

```powershell
# 1) Збірка і підготовка теки RustOS (на ПК з Rust)
.\scripts\Build-And-Stage-RustOS-v2.ps1 -ProjectRoot C:\src\rustwinshell -StageDir C:\stage\RustOS
# (покладіть інсталятори rustwtm*/rusfiles* у C:\stage\RustOS\Apps)

# 2) Побудова ISO
.\scripts\Build-LTSC-ISO.ps1 -SourceIso D:\iso\LTSC.iso -PayloadDir C:\stage\RustOS -OutputIso D:\iso\Win10-LTSC-RustOS.iso
# додайте -SetWinlogonShell лише після успішного тесту у віртуальній машині
```
Скрипт копіює payload у `C:\RustOS` всередині образу та додає `Windows\Setup\Scripts\SetupComplete.cmd`, який виконує пост-інсталяцію від SYSTEM до першого входу.

## 7. Особливості LTSC
* VC++ Redistributable в LTSC відсутній: `.cargo\config.toml` вмикає статичний CRT (`+crt-static`), тож exe запускається на чистій системі.
* Під час пост-інсталяції немає мережі: `dxwebsetup.exe` не спрацює, кладіть офлайн-інсталятори. Кожен інсталятор має таймаут (`-InstallerTimeoutSec`, 600 с за замовчуванням).
* `Winlogon\Shell` змінюється лише якщо `C:\RustOS\rust_win_shell.exe` існує; попереднє значення зберігається в `C:\RustOS\Scripts\shell-backup.txt`.
* Якщо оболонка не стартує (чорний екран): `Ctrl+Shift+Esc` -> Файл -> Запустити нове завдання -> `explorer.exe`; далі `Revert-To-Explorer-v2.ps1`.
* GUI на egui потребує OpenGL: у віртуальній машині ввімкніть 3D-прискорення.

* Вікно оболонки на весь екран, але пропускає кліки крізь усе, крім панелі, віджетів і відкритих вікон (опитування курсора ~30 разів/с, у BOOST ~10). Верх екрана резервується під панель через `SPI_SETWORKAREA`. **Це не перевірено на Windows: першочергово протестуйте у VM** клік по програмах, перетягування віджетів, максимізацію вікон і гру в borderless-режимі.
