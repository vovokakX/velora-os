# Changelog

Формат: для каждой версии — что нового, исправления, известные проблемы.
Сначала на русском, затем на английском.

Format: for each version — what is new, fixes, known issues.
Russian first, then English.

## [0.17.0] — 2026-11-29

### Что нового
- Графическая оболочка Lumi: вход, окна с анимациями, панель, меню приложений по Super, приложения Терминал, Файлы, Настройки (десять страниц), О системе. Обои кодом с затемнением и размытием, темы и акцентный цвет. Перерисовываются только изменённые области, не чаще 60 кадров в секунду, в покое кадров нет. Упавшая программа закрывает только своё окно, упавший Lumi запускается снова. Журнал `/var/log/lumi.log`, настройки — `~/.config/lumi/settings.conf` (D52–D61).
- Стартовое меню Live-образа и графический установщик: язык, регион, раскладка, оформление, диск (автоматическая или ручная разметка), пользователь. Масштаб 1x–4x в родном разрешении, анимации, темы Velora Dark, Light и Gamers. Установщик показывает диски с подключёнными разделами и отключает их перед записью (D48–D50).
- Графическая основа `velora-ui`: рисование со сглаживанием, шрифты Inter и JetBrains Mono через fontdue, элементы для мыши и клавиатуры (D47). Консоль ядра показывает картинки по протоколу Kitty (D46).
- Терминал Lumi тоже показывает картинки Kitty. velofetch и в консоли, и в Lumi рисует векторный логотип Velora без фона; ASCII-логотип — запасной вариант (D65).
- Звук: драйвер Intel HDA, `/dev/audio` (48 кГц, 16 бит, стерео) и `/dev/mixer`; в Lumi — громкость на панели и раздел «Звук» в Настройках (D62).
- Служба сети `/dev/netctl` с сохранёнными сетями Wi-Fi, окошко сети на панели Lumi и раздел «Сеть» в Настройках. Карты Intel Wi-Fi находятся и сбрасываются (D63).
- Обновление системы: `velora update` ставит подписанное обновление с GitHub Releases по HTTPS или с флешки (`--from`) в свободный слот на диске, `velora back` возвращает прежнюю версию. Файлы и настройки пользователя не трогаются; обрыв сети или питания оставляет рабочую систему. Подпись ed25519, TLS — rustls с RustCrypto (D64). Этот релиз первым содержит файлы обновления.
- Прерывания xHCI (MSI-X, иначе MSI, иначе опрос), USB-планшеты (абсолютный указатель), псевдотерминалы, вызовы `display`, `diskinfo`, `input_wait`, `umount`, `pty`.
- Ручной запуск в QEMU: `tools/run-qemu.sh` (1920x1080, без растягивания окна при масштабе Windows, перезапуск QEMU после перезагрузки системы под WHPX). CI проверяет эти настройки, тесты `gui` и `lumi` — что система берёт родное разрешение экрана.
- Новые тесты QEMU: `gui`, `clicks`, `fps`, `lumi`, `lumiperf`, `update`.

### Исправления
- Загрузка зависала под WHPX с несколькими процессорами (#45); вытеснение зависало на AMD после записи приоритета задач через CR8 (#48). Путь TPR выбирается при запуске APIC.
- Установщик: строки списков не выбирались мышью (#52); диск с подключёнными разделами выглядел как «диск не найден» (#55).
- USB: щелчки терялись при движении указателя, когда xHCI опрашивается (#56); большая блокировка ядра переходила между процессорами без работы (#58).
- Lumi: «призраки» окон после закрытия и сворачивания (#60); ползунки затемнения и размытия обоев тормозили (#62).
- velofetch в терминале Lumi показывал ASCII-логотип вместо картинки (#69).

### Известные проблемы
- Wi-Fi: загрузка прошивки, 802.11 и WPA2 не реализованы (NOT IMPLEMENTED); на железе не проверено.
- Обновления: нет автоматического возврата, если новое ядро не загрузится — прежняя версия выбирается в меню загрузки. `rustls-rustcrypto` — версия alpha без аудита.
- Звук: только воспроизведение, без микрофона, HDMI и смешивания нескольких программ.
- Картинки Kitty: нет PNG-данных, сжатия, передачи файлами и удаления уже показанных картинок.
- Lumi: нет смены раскладок из Настроек, своих сочетаний клавиш и смены разрешения.
- Под TCG с `-smp 4` ядро иногда встаёт: процессор не просыпается за большой блокировкой (#66, причина не найдена).
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, USB без хабов, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- The Lumi graphical shell: login, animated windows, a panel, the app menu on Super, and the Terminal, Files, Settings (ten pages) and About apps. Wallpapers drawn by code with dimming and blur, themes and an accent colour. Only changed areas are redrawn, at most 60 frames a second, no frames at rest. A crashing program closes only its window; a crashed Lumi is started again. Log `/var/log/lumi.log`, settings in `~/.config/lumi/settings.conf` (D52–D61).
- A start menu on the Live image and a graphical installer: language, region, keyboard, appearance, disk (automatic or manual layout), user. Scale 1x–4x at the native resolution, animations, the Velora Dark, Light and Gamers themes. The installer shows disks with mounted partitions and unmounts them before writing (D48–D50).
- The `velora-ui` toolkit: anti-aliased drawing, the Inter and JetBrains Mono fonts through fontdue, widgets for mouse and keyboard (D47). The kernel console shows Kitty graphics (D46).
- Lumi's terminal shows Kitty images too. velofetch draws the vector Velora mark without a background on the console and in Lumi; the ASCII logo is the fallback (D65).
- Sound: an Intel HDA driver, `/dev/audio` (48 kHz, 16-bit, stereo) and `/dev/mixer`; in Lumi a volume control on the panel and a Sound page in Settings (D62).
- A network manager `/dev/netctl` with saved Wi-Fi networks, a network window on Lumi's panel and a Network page in Settings. Intel Wi-Fi cards are found and reset (D63).
- System updates: `velora update` installs a signed update from GitHub Releases over HTTPS or from a USB drive (`--from`) into the free slot on the disk, and `velora back` returns to an earlier version. The user's files and settings are not touched; a network or power cut leaves a working system. ed25519 signatures, TLS with rustls and RustCrypto (D64). This release is the first with update files.
- xHCI interrupts (MSI-X, else MSI, else polling), USB tablets (absolute pointer), pseudo-terminals, the `display`, `diskinfo`, `input_wait`, `umount` and `pty` calls.
- Manual QEMU runs: `tools/run-qemu.sh` (1920x1080, the window not stretched by Windows display scaling, QEMU started again after the system restarts under WHPX). CI checks these settings; the `gui` and `lumi` tests check that the system takes the display's native resolution.
- New QEMU tests: `gui`, `clicks`, `fps`, `lumi`, `lumiperf`, `update`.

### Fixes
- Boot hung under WHPX with several CPUs (#45); preemption hung on AMD after setting the task priority through CR8 (#48). The TPR path is chosen at APIC start-up.
- Installer: list rows could not be chosen with the mouse (#52); a disk with mounted partitions looked like "no disks found" (#55).
- USB: clicks were lost while the pointer moved with xHCI polled (#56); the kernel lock went round the CPUs without progress (#58).
- Lumi: window ghosts after closing and minimizing (#60); the wallpaper dimming and blur sliders were slow (#62).
- velofetch showed the ASCII logo instead of the picture in Lumi's terminal (#69).

### Known issues
- Wi-Fi: firmware loading, 802.11 and WPA2 are NOT IMPLEMENTED; untested on hardware.
- Updates: no automatic fallback if a new kernel does not boot; the previous version is chosen in the boot menu. `rustls-rustcrypto` is an alpha without an audit.
- Sound: playback only, no microphone, HDMI or mixing of several programs.
- Kitty images: no PNG data, compression, transfer by files or deleting images already shown.
- Lumi: no keyboard layout switching from Settings, no own shortcuts, no resolution change.
- Under TCG with `-smp 4` the kernel sometimes stops: a CPU does not wake up for the kernel lock (#66, cause not found).
- Limitations of earlier versions remain (no signals, one VFS lock, UEFI only, USB without hubs, virtio-blk fails with QEMU 8.2 — #19).

## [0.16.0] — 2026-11-27

### Что нового
- Драйвер сетевых карт Intel e1000/e1000e: 82540EM, 82545EM, 82574L (проверены в QEMU) и встроенные во многие платы I217, I218, I219 (по идентификаторам; на реальном железе не проверены). Сетевая карта теперь — общий интерфейс `NetDevice`: virtio-net или e1000.
- DNS: vlibc разрешает имена (записи A, цепочки CNAME) через сервер из DHCP или из переменной `DNS_SERVER=АДРЕС[:ПОРТ]`, три попытки с таймаутами. Разбор DNS — в крейте `velora-dns` (LGPL, тесты на хосте).
- Команда `host ИМЯ [СЕРВЕР[:ПОРТ]]`; `ping` принимает имена.
- Команда `fetch [-o ФАЙЛ] [-q] URL`: скачивание по HTTP/1.1, до 5 редиректов, тело по Content-Length или chunked; ошибки HTTP и `https://` (TLS нет) сообщаются понятно. Логика HTTP — в крейте `velora-http` с тестами на хосте (решение D45).
- `recvfrom` получил таймаут (пятый аргумент), в vlibc — `UdpSocket::recv_from_timeout`.
- Тесты: тест `net` идёт на e1000 (`VELORA_NET_NIC=e1000e` — на 82574L) с DNS- и HTTP-серверами на хосте и проверяет `host`, `fetch` (редирект, файл, 404, https) и `ping` по имени. Тест ядра проверяет, что TSC всех процессоров согласованы. 195 юнит-тестов на хосте, 101 тест ядра.

### Исправления
- Нет.

### Известные проблемы
- Нет HTTPS (TLS), IPv6, сетевых карт Realtek и Wi-Fi.
- e1000 работает опросом раз в тик (10 мс), без прерываний.
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, USB без хабов, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- An Intel e1000/e1000e network card driver: 82540EM, 82545EM, 82574L (tested in QEMU) and the I217, I218 and I219 built into many boards (by id; untested on real hardware). The network card is now a common `NetDevice` interface: virtio-net or e1000.
- DNS: vlibc resolves names (A records, CNAME chains) through the server from DHCP or the `DNS_SERVER=ADDRESS[:PORT]` variable, three tries with timeouts. DNS handling is in the `velora-dns` crate (LGPL, host tests).
- The `host NAME [SERVER[:PORT]]` command; `ping` takes names.
- The `fetch [-o FILE] [-q] URL` command: HTTP/1.1 downloads, up to 5 redirects, bodies by Content-Length or chunked; HTTP errors and `https://` (no TLS) are reported clearly. The HTTP logic is in the `velora-http` crate with host tests (decision D45).
- `recvfrom` has a timeout (fifth argument); vlibc has `UdpSocket::recv_from_timeout`.
- Tests: the `net` test runs on e1000 (`VELORA_NET_NIC=e1000e` for the 82574L) with DNS and HTTP servers on the host and checks `host`, `fetch` (redirect, file, 404, https) and `ping` by name. A kernel test checks that all processors' TSCs agree. 195 host unit tests, 101 kernel tests.

### Fixes
- None.

### Known issues
- No HTTPS (TLS), IPv6, Realtek network cards or Wi-Fi.
- The e1000 is polled every tick (10 ms), without interrupts.
- Earlier limitations remain (no signals, one VFS lock, UEFI only, USB without hubs, virtio-blk does not work with QEMU 8.2 — #19).

## [0.15.0] — 2026-11-27

### Что нового
- USB: драйвер контроллера xHCI. Передача контроллера от BIOS, сброс, кольца команд и событий, сброс портов, адресация устройств, управляющие, массовые и прерывающие передачи (решение D44).
- USB-клавиатура (HID boot protocol): клавиши переводятся в скан-коды PS/2 и идут через тот же декодер, поэтому раскладки EN/RU, Alt+Shift и Ctrl+C работают так же, как у PS/2.
- USB-мышь (HID boot protocol): события доступны в `/dev/mouse` пакетами по 4 байта (кнопки, dx, dy, колесо).
- USB-флешки (bulk-only transport, SCSI): блочные устройства `usb0`, `usb1`, ...; разделы GPT и FAT32 монтируются в `/mnt/usb0p1` и т. д. При загрузке с `velora-usb.img` система видит свою флешку и хранит на ней журнал паники.
- Разбор дескрипторов USB, отчётов HID и команд SCSI — в крейте `velora-usb` с тестами на хосте. Параметр ядра `velora.nousb` выключает USB.
- Тесты: тесты ядра в QEMU подключают usb-kbd, usb-mouse и usb-storage; ввод с клавиатуры идёт через USB, проверяются движение и щелчок мыши, чтение и запись файлов на флешке (запись проверяется на хосте после каждой загрузки). Тест `usb` проверяет, что загрузочная флешка видна и на ней журнал паники. 187 юнит-тестов на хосте, 100 тестов ядра.

### Исправления
- Тест ядра `kernel_threads_are_preempted` иногда не укладывался в минуту в CI: три вычисляющих потока ядра на одном процессоре держали большую блокировку между тиками, и поток тестов просыпался с большим опозданием. Теперь они работают на процессоре 0, где идут часы; ограничение описано в D43. Найдено сторожем тестовой сборки, который печатает состояние планировщика, блокировки и историю её операций.

### Известные проблемы
- Не поддерживаются USB-хабы (устройства за хабом не видны) и подключение устройств после загрузки.
- Светодиоды USB-клавиатуры (Caps Lock, Num Lock) не переключаются.
- USB опрашивается раз в тик (10 мс), прерывания MSI не используются.
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, нет DNS, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- USB: an xHCI host controller driver. BIOS handoff, reset, command and event rings, port reset, device addressing, control, bulk and interrupt transfers (decision D44).
- USB keyboards (HID boot protocol): keys become PS/2 scancodes and go through the same decoder, so the EN/RU layouts, Alt+Shift and Ctrl+C work as with PS/2.
- USB mice (HID boot protocol): events are available in `/dev/mouse` as 4-byte packets (buttons, dx, dy, wheel).
- USB flash drives (bulk-only transport, SCSI): block devices `usb0`, `usb1`, ...; GPT partitions and FAT32 are mounted at `/mnt/usb0p1` and so on. Booted from `velora-usb.img`, the system sees its drive and keeps the panic log there.
- USB descriptor, HID report and SCSI command handling is in the `velora-usb` crate with host tests. The `velora.nousb` kernel parameter turns USB off.
- Tests: the QEMU kernel tests attach usb-kbd, usb-mouse and usb-storage; keyboard input goes through USB, mouse movement and a click are checked, files are read and written on the drive (the write is checked on the host after each boot). The `usb` test checks that the boot drive is visible and holds the panic log. 187 host unit tests, 100 kernel tests.

### Fixes
- The kernel test `kernel_threads_are_preempted` sometimes did not finish within a minute in CI: three computing kernel threads on one processor held the big lock between ticks and the test thread woke up very late. They now run on processor 0, which keeps the clock; the limitation is described in D43. Found with the test build's watchdog, which prints the scheduler state, the lock and its operation history.

### Known issues
- USB hubs (devices behind a hub are not seen) and devices connected after boot are not supported.
- USB keyboard LEDs (Caps Lock, Num Lock) do not change.
- USB is polled every tick (10 ms); MSI interrupts are not used.
- Earlier limitations remain (no signals, one VFS lock, UEFI only, no DNS, virtio-blk does not work with QEMU 8.2 — #19).

## [0.14.0] — 2026-11-27

### Что нового
- Многопроцессорность: ядро запускает все процессоры (до 64) через запрос MP загрузчика Limine. У каждого процессора свои GDT, TSS со стеками IST, данные процессора, локальный APIC и таймер, поток простоя.
- Программы работают на всех ядрах параллельно. Процесс получает наименее загруженный процессор при запуске; все его потоки работают на нём.
- Большая блокировка ядра (билетная, рекурсивная для процессора): код ядра выполняется на одном процессоре за раз (решение D43). Поток ядра, занятый вычислениями, отдаёт её ждущим процессорам на каждом тике.
- Межпроцессорные прерывания: перепланирование (вектор 0xF0) и NMI, которым паника останавливает остальные процессоры.
- `velofetch` показывает число работающих ядер.
- Тесты: все тесты QEMU идут с `-smp 4`. Новые тесты ядра: все процессоры в сети; четыре вычисляющие программы оказываются на четырёх разных ядрах и каждая идёт почти с той же скоростью, что одна; остановка программы, работающей на другом ядре; согласованность большой блокировки. 178 юнит-тестов на хосте, 97 тестов ядра.

### Исправления
- Процессоры, ждущие блокировку ядра, не крутятся в цикле, а останавливаются (`hlt`) до пробуждения прерыванием 0xF1. Раньше, пока один процессор опрашивал диск virtio-blk, три других непрерывно крутились; на машине с четырьмя ядрами хоста это отнимало всё время у потока ввода-вывода QEMU, запрос к диску не завершался, и тесты ядра иногда зависали (в QEMU на Windows и в CI). Найдено с помощью журнала операций блокировки и сторожа в тестовой сборке, которые остаются в ней.
- Тест ядра времени RTC учитывает время с загрузки: на медленном эмуляторе тесты до него могли идти дольше 120 с, и он ложно падал.

### Известные проблемы
- Системные вызовы разных процессоров не выполняются параллельно (одна блокировка ядра); опрос диска с выключенными прерываниями задерживает вход в ядро остальным процессорам.
- Потоки одной программы работают на одном ядре.
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, нет DNS, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- Multiprocessing: the kernel starts every processor (up to 64) through the Limine MP request. Each one has its own GDT, TSS with IST stacks, per-CPU data, local APIC and timer, and idle thread.
- Programs run on all cores in parallel. A process gets the least loaded processor when it starts, and all its threads run there.
- A big kernel lock (a ticket lock, recursive per CPU): kernel code runs on one processor at a time (decision D43). A kernel thread that computes hands it to waiting processors at every tick.
- Interprocessor interrupts: rescheduling (vector 0xF0) and the NMI with which a panic stops the other processors.
- `velofetch` shows the number of running cores.
- Tests: every QEMU test runs with `-smp 4`. New kernel tests: all processors online; four computing programs land on four different cores and each runs almost as fast as one alone; stopping a program that runs on another core; consistency of the big kernel lock. 178 host unit tests, 97 kernel tests.

### Fixes
- Processors waiting for the kernel lock do not spin but halt (`hlt`) until interrupt 0xF1 wakes them. Before, while one processor polled a virtio-blk disk, the other three spun nonstop; on a host with four cores this took all the time from QEMU's I/O thread, the disk request never completed and the kernel tests sometimes hung (in QEMU on Windows and in CI). Found with the lock operation log and the watchdog of the test build, which stay there.
- The kernel RTC test accounts for the time since boot: on a slow emulator the tests before it could take longer than 120 s and it failed falsely.

### Known issues
- System calls on different processors do not run in parallel (one kernel lock); disk polling with interrupts off delays kernel entry on the other processors.
- Threads of one program run on one core.
- Earlier limitations remain (no signals, one VFS lock, UEFI only, no DNS, virtio-blk does not work with QEMU 8.2 — #19).

## [0.13.0] — 2026-11-26

### Что нового
- Кнопка питания: ядро включает режим ACPI (SMI_CMD/ACPI_ENABLE), если прошивка этого не сделала, направляет прерывание SCI и включает фиксированное событие кнопки питания. Нажатие записывает данные на диски и выключает компьютер (решение D42).
- Все события общего назначения (GPE) выключаются при загрузке, чтобы включённое прошивкой событие не вызывало SCI без конца.
- Выключение: значения `_S5` ищутся в DSDT и SSDT, разбор понимает все кодировки целых AML и пропускает ссылки на `_S5` внутри кода. SLP_TYP записывается в PM1_CNT с сохранением остальных битов; для ACPI с аппаратным сокращением — в регистр SLEEP_CONTROL.
- Расширенные адреса FADT (X_PM1a/b_EVT_BLK, X_PM1a/b_CNT_BLK, X_GPE0/1_BLK) используются, если это порты ввода-вывода.
- Перезагрузка через регистр сброса ACPI в памяти и в конфигурации PCI (раньше только в портах).
- Тесты: тест `boot` выключает машину кнопкой питания (`system_powerdown` в QEMU), тест `usb` проверяет `reboot`, тест ядра проверяет режим ACPI, маршрут SCI и событие кнопки. 178 юнит-тестов на хосте, 93 теста ядра.

### Исправления
- Нет.

### Известные проблемы
- Интерпретатора AML нет: `_PTS` перед выключением не выполняется; кнопка питания, сделанная методом управления (часто у ноутбуков), и устройства событий ACPI с аппаратным сокращением не обрабатываются. На таких машинах выключайте командой `shutdown`.
- Блоки PM1 и GPE в памяти (а не в портах) не поддерживаются; на ПК x86 они почти не встречаются.
- Используется одно ядро процессора; клавиатура только PS/2; сеть только virtio-net (этапы 14–16).
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, нет DNS, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- Power button: the kernel switches the firmware to ACPI mode (SMI_CMD/ACPI_ENABLE) when it has not done so, routes the SCI interrupt and enables the fixed power button event. A press flushes the disks and turns the computer off (decision D42).
- All general-purpose events (GPEs) are turned off at boot, so that an event the firmware left enabled cannot raise the SCI forever.
- Power off: the `_S5` values are looked up in the DSDT and the SSDTs; the parser understands every AML integer encoding and skips references to `_S5` inside code. SLP_TYP is written to PM1_CNT keeping the other bits; on hardware-reduced ACPI to the SLEEP_CONTROL register.
- Extended FADT addresses (X_PM1a/b_EVT_BLK, X_PM1a/b_CNT_BLK, X_GPE0/1_BLK) are used when they are I/O ports.
- Restart through the ACPI reset register in memory and in PCI configuration space (before: I/O ports only).
- Tests: the `boot` test turns the machine off with the power button (`system_powerdown` in QEMU), the `usb` test checks `reboot`, and a kernel test checks ACPI mode, the SCI route and the button event. 178 host unit tests, 93 kernel tests.

### Fixes
- None.

### Known issues
- No AML interpreter: `_PTS` is not run before powering off; a control-method power button (common on laptops) and hardware-reduced ACPI event devices are not handled. Use `shutdown` on such machines.
- PM1 and GPE blocks in memory (instead of I/O ports) are not supported; x86 PCs hardly ever use them.
- One CPU core is used; PS/2 keyboard only; virtio-net only (stages 14–16).
- Earlier limitations remain (no signals, one VFS lock, UEFI only, no DNS, virtio-blk does not work with QEMU 8.2 — #19).

## [0.12.0] — 2026-11-26

### Что нового
- Образ для флешки `velora-usb.img` (64 МиБ): GPT и раздел EFI FAT32 с загрузчиком, ядром и initramfs. Собирается вместе с ISO утилитой `tools/mkusb` и выкладывается в релиз с контрольной суммой. Инструкция по записи и загрузке на реальном компьютере — `docs/hardware.md` (решение D41).
- Таймеры: TSC и таймер APIC калибруются по HPET, при его отсутствии — по таймеру ACPI PM, и только в последнюю очередь по PIT. Без PIT система больше не останавливается. Журнал загрузки сообщает источник калибровки и инвариантен ли TSC (D40).
- Журнал паники на диске: при панике или фатальном исключении ядро записывает отчёт и последние сообщения в `velora-panic.log` на разделе EFI Velora (или на любом томе FAT, где этот файл создан заранее). При следующей загрузке журнал переносится в `velora-panic.prev.log` и выводится предупреждение (D39).
- Журнал ядра: последние 64 КиБ сообщений доступны через `/dev/kmsg`, команда `dmesg`.
- Консоль: на экранах шириной от 2560 точек шрифт увеличивается вдвое; параметр ядра `velora.fontscale=1..4`.
- `velora-fsck --cat ПУТЬ` выводит файл из образа диска (так тесты читают журнал паники).
- Тесты: новый тест `qemu_run.py usb` загружает `velora-usb.img` как USB-накопитель на контроллере xHCI без CD и без HPET, проверяет калибровку по таймеру ACPI PM, вход и `dmesg`. Тесты ядра сравнивают частоту TSC по HPET, таймеру ACPI PM и PIT, проверяют масштаб шрифта, инверсию и курсор. После каждой загрузки ktest хост читает журнал паники с тестового диска, вторая загрузка находит журнал первой. 176 юнит-тестов на хосте, 92 теста ядра.

### Исправления
- Нет.

### Известные проблемы
- С флешки журнал паники не пишется: USB появится на этапе 15. Пишется на раздел EFI установленной системы (SATA, NVMe, virtio).
- Если паника случилась посреди запроса к тому же диску, запись журнала может не удаться (выводится сообщение).
- `/dev/kmsg` лучше читать одним вызовом (так делает `dmesg`): вывод журнала на консоль сам попадает в журнал.
- Используется одно ядро процессора; клавиатура только PS/2; сеть только virtio-net (этапы 14–16).
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, нет DNS, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- A USB drive image, `velora-usb.img` (64 MiB): a GPT and a FAT32 EFI partition with the bootloader, the kernel and the initramfs. It is built together with the ISO by `tools/mkusb` and published in releases with a checksum. How to write it and boot a real computer: `docs/hardware.md` (decision D41).
- Timers: the TSC and the APIC timer are calibrated against the HPET, without one against the ACPI PM timer, and only as a last resort against the PIT. The system no longer stops without a PIT. The boot log names the calibration source and whether the TSC is invariant (D40).
- Panic log on disk: on a panic or a fatal exception the kernel writes the report and the latest messages to `velora-panic.log` on the Velora EFI partition (or any FAT volume where the file was created beforehand). At the next boot the log moves to `velora-panic.prev.log` and a warning is printed (D39).
- Kernel log: the last 64 KiB of messages are available through `/dev/kmsg`, command `dmesg`.
- Console: the font is doubled on screens at least 2560 pixels wide; kernel parameter `velora.fontscale=1..4`.
- `velora-fsck --cat PATH` prints a file from a disk image (the tests read the panic log this way).
- Tests: a new `qemu_run.py usb` test boots `velora-usb.img` as a USB drive on an xHCI controller, with no CD and no HPET, and checks calibration against the ACPI PM timer, login and `dmesg`. Kernel tests compare the TSC rate measured against the HPET, the ACPI PM timer and the PIT, and check the font scale, reverse video and the cursor. After each ktest boot the host reads the panic log from the test disk, and the second boot finds the first one's log. 176 host unit tests, 92 kernel tests.

### Fixes
- None.

### Known issues
- No panic log when running from a USB drive: USB support comes in stage 15. The log is written to the EFI partition of an installed system (SATA, NVMe, virtio).
- If the panic interrupted a request on the same disk, writing the log may fail (a message says so).
- `/dev/kmsg` is best read in one call (as `dmesg` does): printing the log on the console adds to the log.
- One CPU core is used; PS/2 keyboard only; virtio-net only (stages 14–16).
- Earlier limitations remain (no signals, one VFS lock, UEFI only, no DNS, virtio-blk does not work with QEMU 8.2 — #19).

## [0.11.0] — 2026-11-26

### Что нового
- Текстовый редактор Plume, команда `plume [ФАЙЛ]`. Открывает файл или создаёт новый, сохраняет (`^S`) и сохраняет под другим именем (`^O`, с вопросом, если файл уже есть). Поиск без учёта регистра, в том числе для кириллицы (`^W`, следующее совпадение — `^N`), переход к строке (`^L`). Вырезать строку (`^K`, повторные `^K` добавляют строки) или выделенный текст (`^B` ставит отметку) и вставить (`^U`). Две строки подсказок внизу, справка по `^G`.
- Plume работает с UTF-8 и кириллицей (Alt+Shift переключает раскладку). Окончания строк CRLF сохраняются как были. Файл с неверным UTF-8 открывается только для чтения.
- Защита от потери изменений: `^X` при несохранённых изменениях спрашивает, сохранить ли их (Y/N, на русской раскладке Д/Н; `^C` — отмена). Если запись не удалась, редактор не закрывается.
- Логика редактора — библиотека `libc/editor` (`velora-editor`) без ввода-вывода, с 30 юнит-тестами на хосте. Экран обновляется только в изменившихся строках (решение D38).
- Консоль ядра: видимый курсор (подчёркивание), инверсия цвета (SGR 7/27), скрытие и показ курсора (`ESC[?25l`/`ESC[?25h`), очистка до конца экрана (`ESC[J`).
- Тест `boot` в QEMU: в Plume создаётся файл с кириллицей, сохраняется после вопроса при выходе, затем открывается снова, ищется строка, она вырезается, вставляется и файл сохраняется `^S`; содержимое проверяется командой `cat`.
- Тесты: 171 юнит-тест на хосте (30 новых — редактор), 90 тестов ядра, 34 проверки в `vtest`.

### Исправления
- Символ UTF-8, разорванный между двумя вызовами `write` на консоль, показывался как два U+FFFD (#28).
- `tests/qemu_run.py`: `Session.wait` после двух совпадений в незаконченной строке пропускал следующую строку вывода (#29). Для теста `boot` в `test.sh` время увеличено до 300 с.

### Известные проблемы
- В Plume нет отмены действий (undo), автоматического отступа, переноса длинных строк (строка сдвигается по горизонтали) и подсветки синтаксиса.
- Plume не следит за изменением размера экрана во время работы.
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, нет DNS, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- The Plume text editor, the `plume [FILE]` command. It opens a file or creates a new one, saves (`^S`) and saves under another name (`^O`, with a question if the file exists). Case-insensitive search, Cyrillic included (`^W`, next match `^N`), go to a line (`^L`). Cut a line (`^K`; repeated `^K` adds lines) or the marked text (`^B` sets the mark) and paste (`^U`). Two lines of key hints at the bottom, help on `^G`.
- Plume handles UTF-8 and Cyrillic (Alt+Shift switches the layout). CRLF line ends are kept as they were. A file with invalid UTF-8 opens read-only.
- Protection against losing changes: `^X` with unsaved changes asks whether to save them (Y/N, also the Russian-layout keys; `^C` cancels). If writing fails the editor stays open.
- The editor logic is the `libc/editor` library (`velora-editor`) without I/O, with 30 host unit tests. Only changed rows of the screen are redrawn (decision D38).
- Kernel console: a visible cursor (an underline), reverse video (SGR 7/27), hiding and showing the cursor (`ESC[?25l`/`ESC[?25h`), erase to the end of the screen (`ESC[J`).
- The QEMU `boot` test creates a file with Cyrillic text in Plume, saves it after the question on exit, opens it again, searches for a line, cuts it, pastes it and saves with `^S`; `cat` checks the content.
- Tests: 171 host unit tests (30 new for the editor), 90 kernel tests, 34 checks in `vtest`.

### Fixes
- A UTF-8 character split between two `write` calls to the console was shown as two U+FFFD (#28).
- `tests/qemu_run.py`: after two matches in the unfinished last line, `Session.wait` skipped the next output line (#29). `test.sh` gives the `boot` test 300 s.

### Known issues
- Plume has no undo, auto-indent, wrapping of long lines (the line scrolls sideways) or syntax highlighting.
- Plume does not follow changes of the screen size while it runs.
- Earlier limitations remain (no signals, one VFS lock, UEFI only, no DNS, virtio-blk does not work with QEMU 8.2 — #19).

## [0.10.0] — 2026-11-26

### Что нового
- Сеть. Драйвер virtio-net и собственный сетевой стек `velora-net`: Ethernet, ARP, IPv4, ICMP echo, UDP, клиент DHCP, TCP. Описание — `docs/network.md`.
- При загрузке система получает адрес по DHCP и сообщает его в журнале загрузки.
- TCP: установка соединения в обе стороны (`connect`, `listen`/`accept`), окно получателя, повторная передача по таймеру и после трёх повторных подтверждений, закрытие и полузакрытие (`shutdown`), RST.
- Системные вызовы сокетов: `socket`, `bind`, `listen`, `accept`, `connect`, `sendto`, `recvfrom`, `shutdown`, `netinfo`, `ping`. Сокеты — файловые дескрипторы, `read`, `write` и `close` с ними работают.
- vlibc: `net::TcpStream`, `TcpListener`, `UdpSocket`, `netinfo`, `ping`.
- Команды `ip`, `ping` и `nc` (TCP-клиент и сервер на одно соединение).
- Тесты: 141 юнит-тест на хосте (13 новых — сетевой стек, в том числе передача при потере около 20 % кадров), 90 тестов ядра (новый: DHCP и ping шлюза QEMU), 34 проверки в `vtest`. Новый тест `qemu_run.py net`: DHCP, `ping`, обмен по TCP с сервером на хосте в обе стороны через сеть QEMU.

### Исправления
- Нет.

### Известные проблемы
- Нет DNS: адреса указываются только числами.
- TCP не собирает сегменты, пришедшие не по порядку (их повторяет отправитель); нет управления перегрузкой, масштаба окна, SACK и проб нулевого окна.
- Поддерживается одна сетевая карта virtio-net и только IPv4. Аренда DHCP не продлевается, фрагментация IP не поддерживается.
- Нет `select`/`poll` и неблокирующих сокетов.
- В сети QEMU (slirp) соединение с закрытым портом хоста завершается по таймауту (около 15 с), потому что slirp не отвечает RST.
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, только UEFI, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- Networking: a virtio-net driver and a network stack of our own, `velora-net`: Ethernet, ARP, IPv4, ICMP echo, UDP, a DHCP client, TCP. See `docs/network.md`.
- At boot the system gets an address by DHCP and reports it in the boot log.
- TCP: connections in both directions (`connect`, `listen`/`accept`), the receiver's window, retransmission on a timer and after three duplicate acknowledgements, close and half-close (`shutdown`), RST.
- Socket system calls: `socket`, `bind`, `listen`, `accept`, `connect`, `sendto`, `recvfrom`, `shutdown`, `netinfo`, `ping`. Sockets are file descriptors; `read`, `write` and `close` work on them.
- vlibc: `net::TcpStream`, `TcpListener`, `UdpSocket`, `netinfo`, `ping`.
- Commands `ip`, `ping` and `nc` (a TCP client and a one-connection server).
- Tests: 141 host unit tests (13 new for the network stack, including a transfer with about 20 % frame loss), 90 kernel tests (new: DHCP and ping of the QEMU gateway), 34 checks in `vtest`. A new `qemu_run.py net` test: DHCP, `ping`, TCP with a server on the host in both directions through QEMU's network.

### Fixes
- None.

### Known issues
- No DNS: addresses are numeric only.
- TCP does not reassemble out-of-order segments (the sender repeats them); no congestion control, window scaling, SACK or zero-window probes.
- One virtio-net card and IPv4 only. The DHCP lease is not renewed; IP fragmentation is not supported.
- No `select`/`poll` or non-blocking sockets.
- On QEMU's slirp network a connection to a closed host port ends by timeout (about 15 s) because slirp does not answer with RST.
- Earlier limitations remain (no signals, one VFS lock, UEFI only, virtio-blk does not work with QEMU 8.2 — #19).

## [0.9.0] — 2026-11-26

### Что нового
- Установщик `velora-setup`: в Live-режиме (загрузка с ISO) спрашивает диск, имя пользователя, пароли пользователя и root, просит подтверждение (`yes`) и устанавливает систему. Режим без вопросов `--auto` нужен для тестов. Описание — `installer/README.md`.
- Разметка GPT: раздел EFI (FAT32, 64 МиБ) с загрузчиком Limine, ядром и `limine.conf`, и корневой раздел с VeloraFS на остальном месте. Таблица GPT читается и пишется crate `velora-gpt`; при повреждённой основной таблице используется резервная.
- Ядро находит разделы GPT и показывает их как отдельные устройства (`vd0p1`, `vd0p2`). Параметр `velora.root=PARTUUID=<GUID>` монтирует корень с раздела VeloraFS. В установленной системе домашние каталоги и `/root` хранятся на диске.
- Команды `df` (файловые системы и свободное место) и `passwd` (смена пароля, только root).
- Системный вызов `getrandom`: RDRAND, если процессор его поддерживает, вместе с TSC. Используется для GUID разделов и солей паролей.
- `kstrip`: ядро для установленной системы без отладочных данных (около 500 КиБ вместо 5,4 МиБ).
- Тесты: 128 юнит-тестов на хосте (7 новых: GPT, kstrip), 89 тестов ядра, 33 проверки в `vtest`. Новый тест установки в QEMU проходит три шага:
  - загрузка с ISO на чистый диск: установщик в интерактивном режиме отказывается без изменений, затем идёт автоматическая установка;
  - загрузка только с диска: прежний пароль Live-образа не подходит, вход новым пользователем, файлы, `df` показывает VeloraFS в корне, `passwd`;
  - ещё одна загрузка с диска: файлы и новый пароль на месте.
  После каждого шага разделы проверяются на хосте программами `velora-fsck` и `fsck.fat`.

### Исправления
- Нет.

### Известные проблемы
- Установка занимает весь диск: двух систем на одном диске и сохранения прежних разделов нет.
- Загрузка установленной системы — только через UEFI; BIOS не поддерживается.
- Проверена загрузка с дисков virtio-blk в QEMU. С AHCI и NVMe установка должна работать так же, но в тестах это не проверяется.
- Системных вызовов `mount`/`umount` нет. Установщик пишет файловые системы напрямую через `/dev` и отказывается работать с дисками, смонтированными в `/mnt`.
- Если у процессора нет RDRAND, случайные данные получаются из TSC и менее надёжны.
- `passwd` доступен только root: программ с setuid нет.
- Ограничения прошлых версий остаются (сигналов нет, одна блокировка VFS, virtio-blk не работает с QEMU 8.2 — #19).

---

### What's new
- The `velora-setup` installer: in the Live system (booted from the ISO) it asks for the disk, the user name, the user's and root's passwords, asks for confirmation (`yes`) and installs the system. `--auto` runs it without questions for tests. See `installer/README.md`.
- GPT layout: an EFI system partition (FAT32, 64 MiB) with the Limine bootloader, the kernel and `limine.conf`, and a VeloraFS root partition in the rest. The `velora-gpt` crate reads and writes GPT and falls back to the backup table when the primary one is damaged.
- The kernel finds GPT partitions and shows them as devices of their own (`vd0p1`, `vd0p2`). `velora.root=PARTUUID=<GUID>` mounts the root from a VeloraFS partition. In an installed system home directories and `/root` are on the disk.
- Commands `df` (file systems and free space) and `passwd` (change a password, root only).
- The `getrandom` system call: RDRAND when the CPU has it, mixed with the TSC. It provides partition GUIDs and password salts.
- `kstrip`: the installed kernel without debug data (about 500 KiB instead of 5.4 MiB).
- Tests: 128 host unit tests (7 new: GPT, kstrip), 89 kernel tests, 33 checks in `vtest`. A new installation test in QEMU runs three steps:
  - boot the ISO with a blank disk: the interactive installer is refused without changes, then the unattended install runs;
  - boot from the disk alone: the old Live password is refused, the new user logs in, works with files, `df` shows VeloraFS at the root, `passwd` runs;
  - boot from the disk again: the files and the new password are still there.
  After every step the partitions are checked on the host with `velora-fsck` and `fsck.fat`.

### Fixes
- None.

### Known issues
- The installation takes the whole disk: no dual boot and no keeping of existing partitions.
- The installed system boots through UEFI only; BIOS is not supported.
- Booting from virtio-blk disks in QEMU is tested. AHCI and NVMe should work the same way but are not covered by the tests.
- No `mount`/`umount` system calls. The installer writes the file systems directly through `/dev` and refuses disks mounted under `/mnt`.
- Without RDRAND the random data comes from the TSC and is weaker.
- `passwd` is for root only: there are no setuid programs.
- Earlier limitations remain (no signals, one VFS lock, virtio-blk does not work with QEMU 8.2 — #19).

## [0.8.0] — 2026-11-26

### Что нового
- Вход в систему. После загрузки появляется приглашение `velora login:`. Пользователи `root` и `user` описаны в `/etc/passwd` и `/etc/group`. Пароли хранятся в `/etc/shadow` (права 0600) только как хеши PBKDF2-HMAC-SHA-256 с солью. В Live-образе пароль обоих пользователей — `velora`, его можно задать при сборке. Неверный пароль отклоняется, после выхода из оболочки снова появляется приглашение.
- Оболочка vsh: редактирование строки, история (стрелки вверх и вниз), дополнение по Tab (команды и пути), цветное приглашение, конвейеры `|`, перенаправления `<`, `>`, `>>`, `2>`, `2>>`, разделители `;`, `&&`, `||`, переменные (`$X`, `${X}`, `$?`, `~`, `export`, `NAME=value cmd`), кавычки, встроенные команды `cd`, `pwd`, `exit`, `export`, `unset`, `history`, `set`. Режимы `vsh -c ЗАДАНИЕ` и `vsh ФАЙЛ`.
- Команды: `ls` (`-l`, `-a`, цвета), `cat`, `cp` (`-r`), `mv`, `rm` (`-r`, `-f`), `mkdir` (`-p`), `touch`, `echo`, `clear`, `ps`, `kill`, `mem`, `uptime`, `date`, `whoami`, `reboot`, `shutdown`, `help`, `velofetch`.
- Ядро: терминал консоли со строчным режимом, режимом без эха и «сырым» режимом. Ctrl+C завершает программу переднего плана, даже если она не читает клавиатуру. Добавлены каналы (pipe), `dup`/`dup2`, рабочий каталог и относительные пути, пользователи (`setuid`, `chmod`, `chown`, проверка прав), `kill`, список процессов, `sysinfo`. Выключение по ACPI S5 и перезагрузка.
- В Live-режиме `/home` и `/root` — файловые системы в памяти; домашний каталог создаётся при первом входе.
- Новые библиотеки с тестами на хосте: `velora-auth` (SHA-256, PBKDF2, файлы учётных записей) и `velora-shell` (язык vsh, редактор строки).
- Тесты: 121 юнит-тест на хосте (14 новых), 89 тестов ядра (6 новых), 32 проверки в `vtest` (7 новых). Тест загрузки через эмулированную клавиатуру проверяет: неверный пароль, вход, около двадцати команд с конвейерами и перенаправлениями, Tab, историю, русскую раскладку, Ctrl+C, выход, вход root и выключение командой `shutdown`.

### Исправления
- Во время разработки найдено и исправлено зависание при завершении процесса с открытым каналом (#24). В выпущенных версиях этой ошибки не было, каналы появились в этой версии.

### Известные проблемы
- Нет сигналов и фоновых заданий (`&`). Ctrl+C завершает только последнюю программу конвейера, остальные завершаются по концу ввода или ошибке записи.
- vsh не умеет переносить длинную строку на следующую строку экрана при редактировании: строка длиннее ширины экрана отображается неверно.
- Пароль нельзя сменить: `/etc/shadow` лежит в initramfs только для чтения (смена пароля — в установщике, этап 9). Файлы в `/home` и `/root` пропадают после перезагрузки.
- Нет `chmod`/`chown` в виде команд (есть системные вызовы и функции vlibc).
- Выключение работает через ACPI S5, а значения `_S5` берутся из DSDT простым поиском без интерпретатора AML. На машинах с необычной DSDT выключение может не сработать, тогда система сообщает об этом и останавливается.
- Ограничения прошлых версий остаются: одна блокировка VFS и опрос дисков, нет разделов GPT и `mount` для программ, virtio-blk не работает с QEMU 8.2 (#19).

---

### What's new
- Login. After boot the `velora login:` prompt appears. The `root` and `user` accounts are in `/etc/passwd` and `/etc/group`; passwords are stored in `/etc/shadow` (mode 0600) only as salted PBKDF2-HMAC-SHA-256 hashes. In the Live image both passwords are `velora`; they can be set at build time. A wrong password is refused, and the prompt returns after the shell exits.
- The vsh shell: line editing, history (Up and Down), Tab completion (commands and paths), a coloured prompt, pipes `|`, redirections `<`, `>`, `>>`, `2>`, `2>>`, separators `;`, `&&`, `||`, variables (`$X`, `${X}`, `$?`, `~`, `export`, `NAME=value cmd`), quotes, built-ins `cd`, `pwd`, `exit`, `export`, `unset`, `history`, `set`. `vsh -c LINE` and `vsh FILE` modes.
- Commands: `ls` (`-l`, `-a`, colours), `cat`, `cp` (`-r`), `mv`, `rm` (`-r`, `-f`), `mkdir` (`-p`), `touch`, `echo`, `clear`, `ps`, `kill`, `mem`, `uptime`, `date`, `whoami`, `reboot`, `shutdown`, `help`, `velofetch`.
- Kernel: a console terminal with a line mode, a no-echo mode and a raw mode; Ctrl+C ends the foreground program even if it does not read the keyboard. Pipes, `dup`/`dup2`, a working directory and relative paths, users (`setuid`, `chmod`, `chown`, permission checks), `kill`, a process list, `sysinfo`. Power off through ACPI S5 and restart.
- In the Live system `/home` and `/root` are file systems in memory; the home directory is created at first login.
- New libraries tested on the host: `velora-auth` (SHA-256, PBKDF2, account files) and `velora-shell` (the vsh language, the line editor).
- Tests: 121 host unit tests (14 new), 89 kernel tests (6 new), 32 checks in `vtest` (7 new). The boot test uses the emulated keyboard to check a wrong password, logging in, about twenty commands with pipes and redirections, Tab, history, the Russian layout, Ctrl+C, logging out, logging in as root and powering off with `shutdown`.

### Fixes
- A hang when a process with an open pipe exited was found and fixed during development (#24). Released versions did not have it; pipes are new in this version.

### Known issues
- No signals or background jobs (`&`). Ctrl+C ends only the last program of a pipeline; the others end at the end of input or on a write error.
- vsh does not wrap a long line while editing: a line wider than the screen is shown wrongly.
- Passwords cannot be changed: `/etc/shadow` is in the read-only initramfs (changing passwords comes with the installer, stage 9). Files in `/home` and `/root` are lost on reboot.
- No `chmod`/`chown` commands (the system calls and vlibc functions exist).
- Power off uses ACPI S5 with the `_S5` values found in the DSDT by a simple search, without an AML interpreter. On machines with an unusual DSDT it may not work; the system then says so and halts.
- Earlier limitations remain: one VFS lock and polled disks, no GPT partitions or `mount` for programs, virtio-blk does not work with QEMU 8.2 (#19).

## [0.7.0] — 2026-11-26

### Что нового
- VFS: общий интерфейс файловых систем, таблица монтирования, разбор путей, права POSIX (владелец, группа, остальные). При загрузке монтируются: `/` — initramfs (только чтение), `/dev` — устройства (`null`, `zero`, `console`, диски), `/tmp` — файловая система в памяти, `/mnt/<диск>` — каждый диск с VeloraFS или FAT.
- VeloraFS — своя файловая система: блоки по 4 КиБ, экстенты, владелец и права у каждого файла, журнал метаданных (каждая операция — транзакция, воспроизведение при монтировании), контрольные суммы CRC32C метаданных, проверка целостности (fsck). Формат описан в `docs/velorafs.md`.
- FAT16 и FAT32: чтение и запись томов с длинными именами, форматирование FAT32.
- Системные вызовы для файлов: `open`, `close`, `seek`, `stat`, `fstat`, `readdir`, `mkdir`, `unlink`, `rename`, `ftruncate`, `sync`, `statfs`. `read` и `write` работают с файлами. У процесса до 64 дескрипторов, 0–2 открыты на консоли, при завершении процесса его файлы закрываются.
- Программы запускаются с любой файловой системы, если у файла есть право на выполнение.
- vlibc: модуль `fs` (`File`, `read_dir`, `stat`, `mkdir`, `remove`, `rename`, `sync`, `statfs`) и функции C `open`, `close`, `lseek`, `mkdir`, `unlink`, `rename`, `sync`.
- `velora-fsck`: проверка томов VeloraFS и FAT в образах дисков на хосте.
- Тесты: 107 юнит-тестов на хосте (35 новых, в том числе отключение питания после каждой записи на диск), 83 теста ядра (7 новых), 25 проверок в `vtest` (10 новых). Тесты ядра запускаются дважды с одним диском. Первая загрузка создаёт VeloraFS и FAT32 и оставляет в журнале незаписанную транзакцию. Вторая проверяет файлы и воспроизведение журнала. После каждой загрузки тома проверяются на хосте программами `velora-fsck` и `fsck.fat`.

### Исправления
- Нет.

### Известные проблемы
- Каждое изменение в VeloraFS — отдельная транзакция с несколькими сбросами кеша диска, поэтому запись многими мелкими частями медленная (решение D26).
- Пока идёт операция с диском, другие потоки не работают: VFS защищена одной блокировкой, драйверы ждут диск опросом (решения D21, D25).
- fsck находит ошибки, но не исправляет их. У данных файлов VeloraFS нет контрольных сумм.
- Нет жёстких и символических ссылок. Нет `chmod`/`chown` для программ и смены пользователя: все процессы работают от root (пользователи — этап 8).
- Нет рабочего каталога: относительный путь отсчитывается от `/`.
- Программы не могут монтировать диски: монтирование выполняется только при загрузке.
- Таблицы разделов не читаются, файловая система ищется только на целом диске (GPT — этап 9).
- FAT: номер файла меняется при переименовании (решение D27), журнала нет, проверки и исправления нет, FAT12 не поддерживается, таблица FAT целиком хранится в памяти.
- С QEMU 8.2 (Ubuntu 24.04) virtio-blk не получает ответов на запросы. С QEMU 9.1 и новее всё работает (#19).

---

### What's new
- VFS: a common file system interface, mount table, path handling and POSIX permissions (owner, group, others). Mounted at boot: `/` is the initramfs (read-only), `/dev` the devices (`null`, `zero`, `console`, disks), `/tmp` a file system in memory, and `/mnt/<disk>` every disk with VeloraFS or FAT.
- VeloraFS, the native file system: 4 KiB blocks, extents, an owner and permissions on every file, a metadata journal (every operation is a transaction, replayed at mount), CRC32C checksums on metadata, an integrity check (fsck). The format is described in `docs/velorafs.md`.
- FAT16 and FAT32: reading and writing volumes with long names, FAT32 formatting.
- File system calls: `open`, `close`, `seek`, `stat`, `fstat`, `readdir`, `mkdir`, `unlink`, `rename`, `ftruncate`, `sync`, `statfs`. `read` and `write` work on files. A process has up to 64 descriptors, 0–2 open on the console, and its files are closed when it exits.
- Programs run from any file system if the file has execute permission.
- vlibc: the `fs` module (`File`, `read_dir`, `stat`, `mkdir`, `remove`, `rename`, `sync`, `statfs`) and the C functions `open`, `close`, `lseek`, `mkdir`, `unlink`, `rename`, `sync`.
- `velora-fsck`: checks VeloraFS and FAT volumes in disk images on the host.
- Tests: 107 host unit tests (35 new, including a power cut after every disk write), 83 kernel tests (7 new), 25 checks in `vtest` (10 new). The kernel tests run twice with the same disk: the first boot creates VeloraFS and FAT32 and leaves an unwritten transaction in the journal, the second checks the files and the journal replay. After each boot the volumes are checked on the host with `velora-fsck` and `fsck.fat`.

### Fixes
- None.

### Known issues
- Every VeloraFS change is its own transaction with several disk cache flushes, so writing in many small pieces is slow (decision D26).
- While a disk operation runs, other threads do not: the VFS is behind one lock and drivers poll the disk (decisions D21, D25).
- fsck finds errors but does not repair them. VeloraFS file data has no checksums.
- No hard or symbolic links. No `chmod`/`chown` for programs and no user switching: every process runs as root (users arrive in stage 8).
- No working directory: a relative path starts at `/`.
- Programs cannot mount disks; mounting happens only at boot.
- Partition tables are not read; a file system is looked for on the whole disk only (GPT comes in stage 9).
- FAT: a file's number changes when it is renamed (decision D27), there is no journal, no check or repair, FAT12 is not supported, and the whole FAT is kept in memory.
- With QEMU 8.2 (Ubuntu 24.04) virtio-blk gets no answers to requests; QEMU 9.1 and newer work (#19).

## [0.6.0] — 2026-11-26

### Что нового
- PCI: перечисление шины с мостами и многофункциональными устройствами, определение размеров 32- и 64-битных BAR, список capabilities. Доступ через ECAM (таблица MCFG) или порты 0xCF8/0xCFC. Логика вынесена в `velora-pci` и проверяется на имитации шины.
- Общий интерфейс дисков `BlockDevice`: чтение, запись, сброс кеша, проверка границ.
- Драйвер virtio-blk (современный virtio 1.x) с прерываниями MSI-X: `vd0`, `vd1`, …
- Драйвер AHCI для дисков SATA (`sd0`, …). Контроллер сбрасывается перед работой, порты CD/DVD (ATAPI) останавливаются.
- Драйвер NVMe: очередь администрирования, очередь ввода-вывода, namespace 1, списки PRP (`nvme0n1`, …).
- Часы реального времени (CMOS RTC) с учётом BCD, 12/24-часового режима и регистра века из FADT. Системное время UTC: `clock_gettime(REALTIME)` и `vlibc::time::realtime()`.
- Разбор таблиц ACPI MCFG и FADT.
- При загрузке ядро печатает найденные устройства PCI, диски и текущее время.
- Тесты: 72 юнит-теста на хосте (10 новых: PCI, RTC, MCFG/FADT), 76 тестов ядра (8 новых), 15 проверок в `vtest`. Тестовый скрипт подключает к QEMU три диска (virtio-blk, AHCI, NVMe). Ядро читает метки, пишет и читает 200 КиБ, проверяет ошибки, а после выхода QEMU скрипт проверяет на хосте, что записи дошли до файлов-образов.

- CI выполняет тесты под KVM с QEMU 9.1 (контейнер Fedora 41).

### Исправления
- На процессорах AMD первое прерывание в работающей программе останавливало систему с #GP: в регистре STAR не было RPL селектора для `sysret` (ошибка с v0.4.0, #20).
- Порты AHCI, оставленные прошивкой включёнными (например, порт CD, с которого шла загрузка), могли писать по DMA в память, которую ядро уже использует. Теперь контроллер сбрасывается, а лишние порты останавливаются до освобождения их буферов.

### Известные проблемы
- С QEMU 8.2 (Ubuntu 24.04) virtio-blk не получает ответов на запросы, и чтение диска завершается по таймауту. С QEMU 9.1 и новее всё работает; причина изучается (#19). Диски AHCI и NVMe на QEMU 8.2 работают.
- Драйверы дисков ждут окончания команды опросом и выполняют одну команду за раз. Прерывание MSI-X от virtio-blk принимается, но пока только подсчитывается (решение D21).
- Устаревшие (legacy, до virtio 1.0) устройства virtio-blk не поддерживаются.
- AHCI: нет передачи управления от BIOS (BOHC); на некоторых реальных машинах это может понадобиться.
- NVMe: используется только namespace 1.
- Поддерживается только сегмент PCI 0.
- Часы RTC только читаются; изменить время нельзя.
- Файловых систем на дисках пока нет (этап 7), обратиться к дискам из программ нельзя.

---

### What's new
- PCI: bus enumeration across bridges and multi-function devices, sizing of 32- and 64-bit BARs, capability lists. Access through ECAM (MCFG table) or ports 0xCF8/0xCFC. The logic lives in `velora-pci` and is tested on a simulated bus.
- A common disk interface `BlockDevice`: read, write, flush, bounds checks.
- virtio-blk driver (modern virtio 1.x) with MSI-X interrupts: `vd0`, `vd1`, …
- AHCI driver for SATA disks (`sd0`, …). The controller is reset before use and CD/DVD (ATAPI) ports are stopped.
- NVMe driver: admin queue, one I/O queue, namespace 1, PRP lists (`nvme0n1`, …).
- Real-time clock (CMOS RTC) with BCD, 12/24-hour mode and the FADT century register. System UTC time: `clock_gettime(REALTIME)` and `vlibc::time::realtime()`.
- ACPI MCFG and FADT parsing.
- At boot the kernel prints the PCI devices, disks and the current time.
- Tests: 72 host unit tests (10 new: PCI, RTC, MCFG/FADT), 76 kernel tests (8 new), 15 checks in `vtest`. The test runner attaches three disks to QEMU (virtio-blk, AHCI, NVMe); the kernel reads signatures, writes and reads back 200 KiB and checks errors; after QEMU exits the runner verifies on the host that the writes reached the image files.

- CI runs the tests under KVM with QEMU 9.1 (Fedora 41 container).

### Fixes
- On AMD CPUs the first interrupt in a running program stopped the system with #GP: the STAR register had no RPL in the `sysret` selector (bug since v0.4.0, #20).
- AHCI ports left running by the firmware (such as the CD port used for booting) could write by DMA into memory the kernel already uses. The controller is now reset and unused ports are stopped before their buffers are freed.

### Known issues
- With QEMU 8.2 (Ubuntu 24.04) virtio-blk gets no answers to requests and disk reads time out. QEMU 9.1 and newer work; the cause is being investigated (#19). AHCI and NVMe disks work on QEMU 8.2.
- Disk drivers poll for completion and run one command at a time. The virtio-blk MSI-X interrupt is received but only counted for now (decision D21).
- Legacy (pre-1.0) virtio-blk devices are not supported.
- AHCI: no BIOS/OS handoff (BOHC); some real machines may need it.
- NVMe: only namespace 1 is used.
- Only PCI segment 0 is supported.
- The RTC is read-only; the time cannot be set.
- There are no file systems on disks yet (stage 7); programs cannot access disks.

## [0.5.0] — 2026-11-26

### Что нового
- Программы загружаются из файлов. Загрузчик ELF64 поддерживает статические исполняемые файлы x86_64 (`ET_EXEC`) и проверяет их: сегменты только в пространстве пользователя, без пересечений, без W+X, без исполняемого стека.
- Интерфейс `ExecFormat` для форматов программ. Формат PE (.exe) распознаётся, его заголовки читаются, но запуск не реализован: ядро отвечает, что нужен Win32-слой.
- initramfs: архив ustar, который загрузчик передаёт ядру как модуль. Это корневая файловая система Live-режима (только чтение). Свой инструмент `mkinitrd` собирает воспроизводимый архив.
- Начальный стек программы по System V: argc, argv, envp, auxv.
- Новые системные вызовы: `spawn` (запуск программы с аргументами и окружением), `wait` (только для своих потомков), `mmap` (анонимная память, W+X запрещено), `munmap`.
- vlibc — библиотека для программ на Rust: точка входа, вывод, ввод с клавиатуры, аргументы и окружение, куча (`Vec`, `String`, `BTreeMap`) на `mmap`, процессы, время, небольшой C API (`include/vlibc.h`).
- Программы: `/bin/hello` (запускается при загрузке) и `/bin/vtest` (14 проверок vlibc и системных вызовов из пространства пользователя).
- Отчёт о памяти учитывает initramfs. В простое занято 5,4 МиБ.
- Тесты: 62 юнит-теста на хосте (12 новых: ELF, PE, tar), 68 тестов ядра (8 новых), 14 проверок в `vtest`. CI проверяет форматирование и clippy для программ и vlibc.

### Исправления
- Нет.

### Известные проблемы
- Поддерживаются только статические исполняемые файлы с фиксированным адресом (без `ET_DYN`, динамической компоновки и ASLR).
- Файлы доступны только для чтения и только из initramfs (VFS и диски — этапы 6–7).
- Запуск программ Windows (.exe) не реализован.
- Программы однопоточные; куча vlibc не защищена от одновременного доступа.
- Потомки завершившегося процесса передаются ядру и убираются им автоматически; дождаться их уже нельзя.

---

### What's new
- Programs load from files. The ELF64 loader supports static x86_64 executables (`ET_EXEC`) and validates them: segments only in user space, no overlaps, no W+X, no executable stack.
- An `ExecFormat` interface for program formats. PE (.exe) files are recognised and their headers read, but running them is not implemented: the kernel reports that the Win32 layer is needed.
- initramfs: a ustar archive the bootloader passes to the kernel as a module; the read-only root file system of the Live system. The own `mkinitrd` tool builds a reproducible archive.
- System V initial program stack: argc, argv, envp, auxv.
- New system calls: `spawn` (start a program with arguments and environment), `wait` (own children only), `mmap` (anonymous memory, W+X refused), `munmap`.
- vlibc, the library for Rust programs: entry point, output, keyboard input, arguments and environment, a heap (`Vec`, `String`, `BTreeMap`) on `mmap`, processes, time, a small C API (`include/vlibc.h`).
- Programs: `/bin/hello` (runs at boot) and `/bin/vtest` (14 checks of vlibc and the system calls from user space).
- The memory report includes the initramfs; 5.4 MiB are in use when idle.
- Tests: 62 host unit tests (12 new: ELF, PE, tar), 68 kernel tests (8 new), 14 checks in `vtest`. CI runs format and clippy checks for programs and vlibc.

### Fixes
- None.

### Known issues
- Only static, fixed-address executables are supported (no `ET_DYN`, dynamic linking or ASLR).
- Files are read-only and only come from the initramfs (VFS and disks in stages 6–7).
- Running Windows programs (.exe) is not implemented.
- Programs are single-threaded; the vlibc heap is not safe for concurrent use.
- Children of an exited process are handed to the kernel and removed automatically; they can no longer be waited for.

## [0.4.0] — 2026-11-26

### Что нового
- Потоки ядра и процессы с собственными адресными пространствами. Половина ядра общая для всех процессов, пользовательская память изолирована.
- Вытесняющий планировщик: round-robin с тремя приоритетами (High, Normal, Idle), квант 10 мс, поток простоя с `hlt`. Сон потоков, очереди ожидания, освобождение стеков и памяти завершившихся потоков и процессов.
- Режим пользователя (ring 3): вход через `iretq`, системные вызовы через `syscall`/`sysret`, `swapgs` и данные процессора через GS. Регистры SSE/FPU сохраняются для каждого потока.
- Системные вызовы: `exit`, `write`, `read` (клавиатура), `yield`, `getpid`, `clock_gettime`, `sleep_ms`. Все указатели проверяются, неверные дают `-EFAULT`. Номера и коды ошибок вынесены в библиотеку `velora-abi`.
- Personality процесса выбирает таблицу системных вызовов. Сейчас есть только нативная; это место для будущего Win32-слоя.
- Права W^X для памяти программ: код нельзя изменить, данные и стек нельзя исполнить.
- Программа, вызвавшая ошибку процессора (обращение к памяти ядра, привилегированная инструкция и т. п.), завершается с понятным сообщением и статусом `128 + номер исключения`. Ядро продолжает работать.
- Стеки потоков используют общие слоты с защитной страницей; освобождённые слоты переиспользуются.
- При загрузке запускается встроенная тестовая программа: «hello from ring 3».
- Тесты: 52 юнит-теста на хосте (2 новых), 60 тестов ядра (17 новых): вытеснение потоков ядра и программ, изоляция памяти, защита памяти ядра, привилегированные инструкции, W^X, раздельные регистры SSE, системные вызовы, отсутствие утечек памяти.

### Исправления
- Виртуальные адреса стеков ядра теперь используются повторно (известная проблема v0.2.0).

### Известные проблемы
- Загрузчика программ из файлов ещё нет: проверочные программы встроены в ядро как плоские бинарники (загрузчик ELF — этап 5).
- Внутри системного вызова ядро не вытесняется (решение D14).
- Используется один процессор.
- `read` возвращает символы сразу, без построчного редактирования (терминальный слой — этап 8).
- Приоритеты строгие: поток High может занять процессор и не пустить потоки Normal (пока никто не использует High).
- Таймер под эмуляцией TCG может идти неточно.

---

### What's new
- Kernel threads and processes with their own address spaces. The kernel half is shared by all processes; user memory is isolated.
- Preemptive scheduler: round robin with three priorities (High, Normal, Idle), a 10 ms time slice, an idle thread using `hlt`. Thread sleep, wait queues, freeing the stacks and memory of finished threads and processes.
- User mode (ring 3): entry via `iretq`, system calls via `syscall`/`sysret`, `swapgs` and per-CPU data through GS. SSE/FPU registers are saved per thread.
- System calls: `exit`, `write`, `read` (keyboard), `yield`, `getpid`, `clock_gettime`, `sleep_ms`. Every pointer is checked; bad ones give `-EFAULT`. Numbers and error codes live in the `velora-abi` library.
- A process personality selects the system call table. Only the native one exists; this is where the Win32 layer will plug in.
- W^X for program memory: code cannot be modified, data and stack cannot be executed.
- A program that causes a CPU exception (touching kernel memory, a privileged instruction, ...) is ended with a clear message and status `128 + vector`; the kernel keeps running.
- Thread stacks use shared slots with guard pages; freed slots are reused.
- Boot runs a built-in test program: "hello from ring 3".
- Tests: 52 host unit tests (2 new), 60 kernel tests (17 new): preemption of kernel threads and programs, memory isolation, kernel memory protection, privileged instructions, W^X, per-thread SSE registers, system calls, no memory leaks.

### Fixes
- Kernel stack virtual addresses are now reused (known issue in v0.2.0).

### Known issues
- No loading programs from files yet: the test programs are built into the kernel as flat binaries (ELF loader in stage 5).
- The kernel is not preempted inside system calls (decision D14).
- Only one CPU is used.
- `read` returns characters immediately, without line editing (terminal layer in stage 8).
- Priorities are strict: a High thread can starve Normal ones (nothing uses High yet).
- The timer can be inaccurate under TCG emulation.

## [0.3.0] — 2026-11-26

### Что нового
- Разбор таблиц ACPI: RSDP, RSDT/XSDT, MADT. Проверяются контрольные суммы и длины. Разбор вынесен в отдельную библиотеку `velora-acpi` с тестами на хосте.
- Локальный APIC в режимах xAPIC и x2APIC, IOAPIC с учётом переназначений ISA-IRQ из MADT. Старые контроллеры 8259 перенастроены и замаскированы.
- Таблица обработчиков прерываний, учёт ложных и необработанных прерываний.
- Калибровка TSC и таймера APIC по PIT. Таймер 100 Гц, время с момента загрузки с точностью до наносекунд, `sleep_ms` с остановкой процессора в простое.
- Драйвер контроллера PS/2 и клавиатуры: скан-коды set 1, расширенные клавиши, Pause, индикаторы Caps/Num/Scroll Lock.
- Раскладки EN (QWERTY) и RU (ЙЦУКЕН), переключение по Alt+Shift. Ctrl+буква даёт управляющий код (Ctrl+C = 0x03) в любой раскладке.
- Очередь событий ввода в ядре. Для проверки клавиатуры добавлена временная строка ввода с эхом; на этапе 8 её заменит оболочка vsh.
- Тесты: 50 юнит-тестов на хосте (22 новых: ACPI, клавиатура и раскладки), 43 теста ядра (9 новых: APIC, IOAPIC, частота таймера, обработчики, ввод с клавиатуры). Тест загрузки печатает текст в обеих раскладках через монитор QEMU и проверяет эхо.

### Исправления
- Нет.

### Известные проблемы
- Нет запасного способа калибровки без PIT. На машинах без PIT загрузка остановится с сообщением об ошибке.
- Используется только один процессор (SMP — после этапа 10).
- USB-клавиатуры (xHCI/HID) не поддерживаются, работает только PS/2 или эмуляция PS/2 в прошивке.
- Индикатор раскладки в строке ввода обновляется только на следующей строке.
- Под эмуляцией без KVM (TCG) таймер может идти неточно (в тестах — до трети).
- Часов реального времени пока нет (RTC — этап 6).

---

### What's new
- ACPI table parsing: RSDP, RSDT/XSDT, MADT, with checksum and length checks. Parsing lives in the separate `velora-acpi` library with host tests.
- Local APIC in xAPIC and x2APIC modes; I/O APICs honouring ISA IRQ overrides from the MADT. The legacy 8259 PICs are remapped and masked.
- Interrupt handler table; spurious and unhandled interrupts are counted.
- TSC and APIC timer calibrated against the PIT. 100 Hz timer, nanosecond time since boot, `sleep_ms` that halts the CPU while idle.
- PS/2 controller and keyboard driver: scancode set 1, extended keys, Pause, Caps/Num/Scroll Lock LEDs.
- EN (QWERTY) and RU (ЙЦУКЕН) layouts, switched with Alt+Shift. Ctrl+letter gives the control code (Ctrl+C = 0x03) in any layout.
- Kernel input event queue. A temporary echoing line editor lets you try the keyboard; the vsh shell replaces it in stage 8.
- Tests: 50 host unit tests (22 new: ACPI, keyboard and layouts), 43 kernel tests (9 new: APIC, I/O APIC, timer rate, handlers, keyboard input). The boot test types text in both layouts through the QEMU monitor and checks the echo.

### Fixes
- None.

### Known issues
- No calibration fallback without a PIT; on such machines boot stops with an error message.
- Only one CPU is used (SMP after stage 10).
- USB keyboards (xHCI/HID) are not supported; only PS/2 or the firmware's PS/2 emulation works.
- The layout indicator in the input line only updates on the next line.
- Without KVM (TCG emulation) the timer can be inaccurate (up to a third off in tests).
- No real-time clock yet (RTC in stage 6).

## [0.2.0] — 2026-11-26

### Что нового
- Аллокатор физических страниц на битовой карте: одиночные страницы, непрерывные блоки с выравниванием, обнаружение двойного освобождения.
- Свои таблицы страниц вместо таблиц загрузчика. HHDM со страницами по 2 МиБ, framebuffer с кешированием write-combining, образ ядра с правами W^X: `.text` только чтение и исполнение, `.rodata` только чтение, данные без исполнения (NX).
- Куча ядра: работают `Box`, `Vec`, `String`, `BTreeMap`. Мелкие объекты выделяются по классам размеров, крупные — целыми страницами; освобождённые страницы используются повторно.
- Стеки ядра с неотображённой защитной страницей. Ядро работает на своём стеке.
- Освобождение памяти загрузчика (около 45 МиБ в QEMU). Данные Limine заранее копируются в ядро, а обращение к ним после освобождения вызывает панику.
- Консоль хранит копию экрана в RAM и больше не читает видеопамять. На реальном железе прокрутка стала быстрее.
- Отчёт о памяти при загрузке. В простое занято 5,2 МиБ (QEMU, 256 МиБ RAM); тест загрузки проверяет, что меньше 64 МиБ.
- Тесты: 28 юнит-тестов на хосте (13 новых для аллокаторов), 34 теста ядра в QEMU (18 новых: страницы, W^X, NX, защитная страница, куча, освобождение памяти загрузчика).
- Скрипт тестов умеет показывать время каждой строки вывода (`--timestamps`).

### Исправления
- Медленная прокрутка консоли из-за чтения видеопамяти (известная проблема v0.1.0).

### Известные проблемы
- Только UEFI; загрузка через BIOS и с USB-накопителя (гибридный образ) не поддерживается.
- Страницы, отданные классам размеров кучи, не возвращаются обратно.
- Виртуальные адреса стеков ядра не используются повторно (освобождение стеков появится вместе с потоками на этапе 4).
- Адреса в стеке вызовов не переводятся в имена функций.
- Прерывания и ввод с клавиатуры ещё не включены. Системой пока нельзя пользоваться: нет процессов и оболочки (этапы 3–8).

---

### What's new
- Bitmap physical frame allocator: single frames, aligned contiguous blocks, double-free detection.
- Own page tables instead of the bootloader's. HHDM with 2 MiB pages, a write-combining framebuffer, a kernel image with W^X permissions: `.text` read+execute, `.rodata` read-only, data non-executable (NX).
- Kernel heap: `Box`, `Vec`, `String`, `BTreeMap` work. Small objects use size classes, large ones whole pages; freed pages are reused.
- Kernel stacks with an unmapped guard page. The kernel runs on its own stack.
- Bootloader memory is released (about 45 MiB in QEMU). Limine data is copied into the kernel first, and using it afterwards panics.
- The console keeps a copy of the screen in RAM and no longer reads video memory, so scrolling on real hardware is faster.
- Memory report at boot. 5.2 MiB in use when idle (QEMU, 256 MiB RAM); the boot test checks it stays below 64 MiB.
- Tests: 28 host unit tests (13 new for the allocators), 34 kernel tests in QEMU (18 new: frames, W^X, NX, guard page, heap, releasing bootloader memory).
- The test runner can timestamp every output line (`--timestamps`).

### Fixes
- Slow console scrolling caused by reading video memory (known issue in v0.1.0).

### Known issues
- UEFI only; BIOS boot and booting from a USB drive (hybrid image) are not supported.
- Pages given to heap size classes are never returned.
- Kernel stack virtual addresses are not reused (freeing stacks comes with threads in stage 4).
- Backtrace addresses are not resolved to function names.
- Interrupts and keyboard input are not enabled yet. The system is not usable yet: no processes or shell (stages 3–8).

## [0.1.0] — 2026-11-26

### Что нового
- Загрузка через UEFI с помощью Limine 12.11.1 (протокол Limine, base revision 6).
- Вывод в последовательный порт COM1 (16550, 115200 бод) и текстовая консоль
  на framebuffer со шрифтом Spleen 8x16 (латиница, кириллица, псевдографика).
- В консоли поддерживаются ANSI-цвета, перемещение курсора и очистка экрана.
- Своя GDT с TSS и отдельными стеками (IST) для double fault, NMI и machine check.
- IDT на все 256 векторов. Исключения процессора выводят отчёт: тип,
  код ошибки, причину page fault, все регистры, CR0–CR4, стек вызовов.
- Обработчик паники с сообщением, местом в коде, регистрами и стеком вызовов.
- Сборка одной командой (`./build.sh`) в Linux и Windows. Свой сборщик ISO
  (`mkiso`: ISO 9660 + El Torito UEFI) и свой генератор FAT16 с длинными
  именами (`velora-fat`).
- Тесты: 15 юнит-тестов на хосте, 16 тестов ядра в QEMU и проверка пути
  паники, тест загрузки с замером времени. CI на GitHub Actions.

### Исправления
- Нет (первая версия).

### Известные проблемы
- Загрузка только через UEFI; BIOS не поддерживается.
- ISO загружается как CD. Запись ISO на USB-накопитель (гибридный образ) не поддерживается.
- Консоль работает только с framebuffer 32 бит на пиксель.
- Прокрутка читает framebuffer напрямую, на реальном железе это медленно.
  Будет исправлено с теневым буфером на этапе 2.
- Адреса в стеке вызовов не переводятся в имена функций. Для этого нужен
  `addr2line` и файл ядра.
- Прерывания (таймер, клавиатура) ещё не включены, ввода нет.

---

### What's new
- UEFI boot through Limine 12.11.1 (Limine protocol, base revision 6).
- Output to the COM1 serial port (16550, 115200 baud) and a framebuffer text
  console with the Spleen 8x16 font (Latin, Cyrillic, box drawing).
- The console supports ANSI colours, cursor movement and screen clearing.
- Own GDT with a TSS and separate IST stacks for double fault, NMI and machine check.
- IDT for all 256 vectors. CPU exceptions print a report: type, error code,
  page fault cause, all registers, CR0–CR4 and a backtrace.
- Panic handler with the message, source location, registers and a backtrace.
- One-command build (`./build.sh`) on Linux and Windows. Own ISO builder
  (`mkiso`: ISO 9660 + El Torito UEFI) and own FAT16 image builder with long
  file names (`velora-fat`).
- Tests: 15 host unit tests, 16 kernel tests in QEMU plus a check of the panic
  path, and a boot test with timing. CI on GitHub Actions.

### Fixes
- None (first release).

### Known issues
- UEFI boot only; BIOS is not supported.
- The ISO boots as a CD. Writing the ISO to a USB drive (hybrid image) is not supported.
- The console only works with 32 bits-per-pixel framebuffers.
- Scrolling reads the framebuffer directly, which is slow on real hardware.
  To be fixed with a shadow buffer in stage 2.
- Backtrace addresses are not resolved to function names. Use `addr2line`
  with the kernel file.
- Interrupts (timer, keyboard) are not enabled yet, so there is no input.
