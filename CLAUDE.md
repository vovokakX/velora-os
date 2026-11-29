# CLAUDE.md — Velora OS

Инструкции для агентов и разработчиков, которые продолжают работу над проектом.

## Цель проекта

Velora OS — операционная система для x86_64, написанная с нуля: своё ядро,
свои драйверы, своё пользовательское окружение. Это не дистрибутив Linux и не
форк. Есть графическая оболочка **Lumi** (ветка `lumi`, D52) и текстовая
консоль. Позже — запуск программ Windows (.exe) через Win32-слой. Архитектура уже оставляет для них место: personality процесса,
интерфейс `ExecFormat` с заготовкой PE, абстракция framebuffer.

Цели производительности: в простое меньше 64 МиБ ОЗУ (сейчас 8,6 МиБ);
загрузка до приглашения входа в QEMU меньше 3 с (сейчас 2,1 с под KVM в
CI вместе с прошивкой, у установленной системы 1,9 с).

Репозиторий: https://github.com/vovokakX/velora-os

## План этапов и статус

| # | Ветка | Содержание | Статус |
|---|---|---|---|
| 1 | `stage-1-boot` | UEFI-загрузка (Limine), framebuffer и COM1, исключения, паника, сборка ISO, CI | готово, v0.1.0 |
| 2 | `stage-2-memory` | Аллокатор страниц, свои таблицы страниц (W^X), куча, стеки с защитной страницей | готово, v0.2.0 |
| 3 | `stage-3-interrupts` | ACPI, LAPIC/IOAPIC, таймер 100 Гц, PS/2, раскладки EN/RU | готово, v0.3.0 |
| 4 | `stage-4-processes` | Потоки, процессы, вытесняющий планировщик, ring 3, `syscall` | готово, v0.4.0 |
| 5 | `stage-5-exec` | Загрузчик ELF, `ExecFormat` + заготовка PE, initramfs, vlibc | готово, v0.5.0 |
| 6 | `stage-6-drivers` | PCI, virtio-blk, AHCI, NVMe, RTC | готово, v0.6.0 |
| 7 | `stage-7-fs` | VFS, FAT16/FAT32, VeloraFS (права, журнал, CRC32C, fsck), файловые вызовы | готово, v0.7.0 |
| 8 | `stage-8-userland` | vsh, команды, пользователи и вход (PBKDF2), velofetch, каналы, терминал | готово, v0.8.0 |
| 9 | `stage-9-installer` | velora-setup: GPT, FAT32 ESP + VeloraFS root, загрузчик; полный E2E-тест | готово, v0.9.0 |
| 10 | `stage-10-network` | virtio-net, ARP, IPv4, ICMP, UDP, DHCP, TCP, сокеты | готово, v0.10.0 |
| 11 | `stage-11-plume` | Текстовый редактор Plume (`plume`, уровня nano), курсор и инверсия в консоли | готово, v0.11.0 |
| 12 | `stage-12-hardware` | Таймеры HPET/ACPI PM/PIT для калибровки, масштаб шрифта, журнал ядра (`dmesg`), журнал паники на FAT, образ `velora-usb.img`, `docs/hardware.md` | готово, v0.12.0 |
| 13 | `stage-13-acpi` | Режим ACPI, SCI, кнопка питания, выключение и перезагрузка через все виды регистров; `_S5` без интерпретатора AML (D42) | готово, v0.13.0 |
| 14 | `stage-14-smp` | Запуск AP, данные на процессор, большая блокировка ядра (D43), планировщик на несколько процессоров; все тесты QEMU с `-smp 4` | готово, v0.14.0 |
| 15 | `stage-15-usb` | xHCI, клавиатура и мышь HID boot protocol, флешки (BOT/SCSI) с разделами и FAT32, `/dev/mouse` (D44) | готово, v0.15.0 |
| 16 | `stage-16-net` | e1000/e1000e, интерфейс `NetDevice`, DNS (`velora-dns`, `DNS_SERVER`), `host`, `ping` по имени, `fetch` (HTTP/1.1) (D45) | готово, v0.16.0 |

Цель этапов 11–16: базовая терминальная ОС, которая работает в QEMU и
готова к запуску на реальном ПК (x86_64, UEFI). Графику не делаем.
Дальше: загрузка через BIOS, Lumi, Win32-слой. Подробности — `docs/roadmap.md`.

## Где мы сейчас

Все этапы 1–16 завершены (последний — v0.16.0). Новых этапов в плане нет;
дальнейшие направления — в `docs/roadmap.md` (хабы USB, Realtek, TLS,
загрузка через BIOS, Lumi, Win32-слой). Этапы делаются строго по одному: следующий
начинается, только когда тесты и CI текущего проходят. Перед каждым
этапом проверить, что уже есть в проекте: готовое и работающее —
пропустить и отметить в плане, частичное — доделать, отсутствующее —
добавить. После каждого этапа обновлять этот файл.

Что уже есть для этапов 14–16 (проверено перед этапом 11). Внешние
crate — только fontdue и его зависимости для `velora-ui` (D47, с согласия
владельца): новые сторонние библиотеки не добавлять без вопроса
пользователю.

После v0.16.0 (ветка `term-graphics`): консоль показывает изображения по
протоколу Kitty (D46, crate `kernel/gfx`), `velofetch` рисует логотип из
`assets/velora-logo.png` картинкой, без графики — ASCII. Тест `boot` делает
снимок экрана (`screendump`), ищет на нём логотип и сохраняет
`build/logs/velofetch.png`.

Графическая основа (ветка `ui-foundation`, D47): `libc/ui` (`velora-ui`) —
рисование со сглаживанием, текст Inter через fontdue, элементы с мышью и
клавиатурой, темы; ядро даёт экран одной программе (`display`, номер 50),
`/dev/keyboard`, мышь PS/2, модель диска (`diskinfo`, 51). Шрифты
скачивает `tools/fetch-fonts.sh` (в `build/fonts`, нужны и тестам на
хосте). `/bin/uidemo` — галерея элементов, её проверяет тест `boot`.
Внешний вид экранов можно смотреть без QEMU:
`cargo run -p velora-ui --example render -- build/ui-preview` (PPM).
Стартовое меню и графический установщик (ветка `gui-installer`, D48):
Live-образ сначала запускает `/bin/velora-start` (графическая установка по
умолчанию через 10 с, установка в терминале, Live-режим); логика установки —
`installer/core` (`velora-install`), экраны — `installer/gui`. Тест `gui`
проходит все экраны и ставит систему; снимки экранов —
`docs/design/installer-screens/` (4K — отрисовка на хосте: OVMF в QEMU не
даёт режимов больше 2560x1440). Все тесты Live-образа выбирают в меню «4»
(Live в консоли, `choose_live`). Выбор оформления пишется в `/etc/velora/*.conf`;
Lumi читает desktop.conf и регион из locale.conf (NOT IMPLEMENTED:
keyboard.conf и язык системы не читаются).
Доводка установщика (ветка `installer-polish`, D49): масштаб ступенями
1x…4x в родном разрешении, текст в линейном свете с привязкой к пикселям,
акцентный цвет (янтарный по умолчанию), тема и акцент применяются сразу с
переходом, анимации элементов и шагов (`libc/ui/src/anim.rs`), вывод только
изменённых пикселей. Планшеты USB (report protocol) → `/dev/pointer`, мышь в
окне QEMU без захвата. Тест `clicks` щёлкает каждый элемент
(`./build.sh --uitest`, `tests/uiclick.py`). Снимки тем и акцентов —
`docs/design/installer-screens/themes/` (отрисовка на хосте, пример
`screens` принимает тему и номер акцента).
Плавность, диски и тема Gamers (ветка `installer-perf`, D50): кадры только
по изменениям (`Ui::plan`, `Canvas::set_frame`, тест на хосте сравнивает с
полными кадрами попиксельно), не чаще 60 в секунду, ввод через
`input_wait` (52), смешивание по два пикселя, F12 — счётчик кадров
(`qemu_run.py fps`). Установщик показывает подключённые при загрузке диски
и отключает их разделы перед записью (`umount`, 31); диск загрузки
(флаг `disk_kind::BOOT`) не предлагается. Тема Velora Gamers вместо
Midnight (контраст текста не ниже 4.5:1 проверяет тест).
Прерывания xHCI (ветка `xhci-msi`, D51): MSI-X, иначе MSI, иначе опрос по
тику (`velora.xhci_poll` — опрос всегда); отчёты клавиатуры и мыши читает
обработчик прерывания, на конечной точке восемь передач, очередь мыши
складывает движения. Указатель рисуется раз за кадр по последней позиции.
`qemu_run.py fps --xhci-polled` проверяет запасной путь.
Графическая оболочка Lumi (ветка `lumi`, D52–D56): crate `velora-lumi`
(`lumi/`: обои, оконный менеджер, композитор по изменённым областям,
панель, меню приложений, вход, приложения Терминал, Файлы, Настройки,
О системе; тесты на хосте с системой в памяти `lumi::fake`, в том числе
попиксельное сравнение с полной перерисовкой) и программа `/bin/lumi`
(`userland/lumi`). Ядро запускает Lumi вместо консольного входа на
установленной системе и в Live-режиме по пункту 3 стартового меню
(клавиша 4 — Live в консоли, её нажимает `choose_live`); код 2 (нет экрана,
шрифтов, `session=console`) — консольный `login`, `velora.text` — тоже
консоль. Псевдотерминалы — вызов `pty` (53), логика линии в
`kernel/tty` (`velora-tty`). Клавиши Super, модификаторы и Ctrl+буква в
`/dev/keyboard`; в velora-ui — `Event::Chord`, `Event::Modifier`,
`Event::RightButton` (`Screen::extended_input`). Владелец экрана может
выключать и перезагружать. Шрифт терминала — JetBrains Mono; в образ
идут подмножества шрифтов (`tools/fontsubset`), крупные блоки кучи vlibc
отображаются отдельно — Lumi в 1080p занимает 47 МиБ, система 56,4 МиБ
(D55). Снимки экранов на хосте:
`cargo run --release -p velora-lumi --example screens -- OUT 1920x1080 dark`
(PPM; `light`, `gamers`), снимки — `docs/design/lumi-screens/`; обои —
пример `wallpapers`, память по частям — пример `memory`, время кадров —
пример `bench`. Настройки пользователя — `~/.config/lumi/settings.conf`
(D60; старый `~/.config/velora/desktop.conf` читается, если нового нет).
Доводка Lumi (ветка `lumi-polish`, PR #61, D57–D60, bug #60):
- «Призраки» окон: каждое окно помнит, где его показал последний кадр
  вместе с тенью и фокусом (`Win::drawn`); `Desktop::sync_windows`
  перерисовывает старое и новое место, после закрытия — последнее место.
  Тень занимает `Desktop::extent(r)` (сдвиг на s(10) вниз плюс `pad`).
  Окно, которое сворачивается, не получает фокус (`Win::hidden`).
  Ctrl+Alt+D (`debug_damage`) закрашивает перерисованные области цветом
  кадра. Тест `every_frame_of_window_animations_matches_a_full_redraw`
  ведёт два рабочих стола одним вводом и сравнивает их после каждого кадра.
- Покой и кадры (D58): в покое Lumi ждёт ввода, вывода терминала или
  таймера до 60 с (часы будят раз в минуту); курсор терминала мигает только
  в окне с фокусом и 10 с после ввода или вывода; сеть проверяется раз в
  3 с, пока нет адреса, потом раз в 30 с. Кадры не чаще 60 в секунду: ввод
  между кадрами копится и сразу двигает указатель; ожидание — сон до тика
  (таймер 100 Гц), остаток — `yield`. Окно закрывается в том же кадре, где
  прочитан конец его программы (иначе в покое ждало бы минуту).
- Замеры: `ProcEntry::cpu_ticks` (вместо поля-заполнителя) — тики потоков
  процесса, столбец TIME в `ps`; Ctrl+Alt+F12 печатает
  `lumi: stats wakeups N frames N busy N ms`, конец перетаскивания —
  `lumi: drag N frames in N ms ...`; режим `qemu_run.py lumiperf`
  (--resolution, --iso) печатает память и процессор в покое, кадры и
  процессор при перетаскивании, память после 2 и 50 окон. Время кадров на
  хосте — пример `bench`. Замеры PR #61 сделаны под TCG (`VELORA_ACCEL` не
  задан): покой 0,20 % процессора, перетаскивание 59 к/с, память 47,2 МиБ и
  без роста после 50 окон.
- Устойчивость (D59): падение программы терминала (статус 101 — паника,
  128 + вектор — исключение; `host::crash_reason`) закрывает только её окно.
  Ядро (`run_sessions`) запускает упавший Lumi снова с `--crashed STATUS`;
  три падения за минуту — консольный вход; статус 0 — выход, 2 — консоль.
  Журнал `/var/log/lumi.log` (Lumi открывает его от root до входа, больше
  256 КиБ — `lumi.log.1`), паника туда — через `vlibc::set_panic_hook`. В
  Live-системе `/var` — память (8 МиБ), установщик создаёт `/var/log`.
  Утечки — тест `lumi/tests/leaks.rs` (считающий аллокатор, 50 окон).
- Настройки (D60): `~/.config/lumi/settings.conf` (старый
  `~/.config/velora/desktop.conf` читается один раз; ключи да/нет
  установщика читаются в новом виде), запись через 0,4 с после последнего
  изменения (`Desktop::flush_settings`). Новое в `Config`: свой акцент
  (`Accent::Custom`), затемнение и размытие обоев (`wallpaper::soften`,
  исходная картинка хранится только пока они включены), прозрачность
  0–100, радиус 0–20 (`Config::round`), скорость анимаций (`Config::dur`),
  масштаб интерфейса без перезапуска (`relayout_windows`), режим и размер
  панели, закреплённые приложения по порядку (`pinned`, `AppId::key`),
  формат часов и дата, привязка к краям, кнопки заголовка слева, размер и
  скорость указателя, естественная прокрутка. Приложение Настройки — десять
  страниц с прокруткой; в velora-ui добавлены `Ctx::slider` и значки
  Display, Window, Dock.
- Панель: умное скрытие (по умолчанию), автоскрытие, всегда видна
  (`panel::Hide`, `tick_panel_hide`); при скрывающейся панели окнам
  доступен весь экран (`work_area`). Прячется через 0,5 с после ухода
  указателя, выезжает у нижнего края (полоса s(32)), по Super и пока
  открыто меню или маленькое окно.
- Пароль: `passwd --serve USER` — Lumi запускает его от root до входа
  (`passwd_helper`), строки «OLD<tab>NEW» в канал, ответ ok или error
  (`Host::change_password`).
- NOT IMPLEMENTED: смена раскладок из Настроек (раскладки PS/2 и USB живут
  в драйверах отдельно, нужен интерфейс в ядре), свои сочетания клавиш,
  смена разрешения. Встроенные приложения — в процессе Lumi, их
  паника перезапускает Lumi. Процессор при перетаскивании не снизился
  (ожидание кадра заканчивается `yield`).
- Звук (ветка `sound-hda`, D62): драйвер Intel HDA — crate `drivers/hda`
  (`velora-hda`: команды, граф виджетов, путь к ЦАП, громкость, кольцевой
  буфер, текст микшера; тесты с поддельным кодеком) и
  `kernel/src/drivers/hda.rs` (CORB/RIRB опросом, после ответа сбрасывать
  RIRBSTS; буфер 256 КиБ, поток `audio`). `/dev/audio` — сэмплы 48 кГц,
  16 бит, стерео; `/dev/mixer` — `volume N`, `mute 0|1`, `output N`. Lumi:
  окошко громкости на панели (`Desktop::volume_controls`, тест
  `the_sound_window_sets_the_volume`), раздел «Звук» в Настройках, щелчок
  и проверка звука — `lumi/src/sound.rs`; громкость в `settings.conf`
  (`volume`, `mute`). Тесты QEMU `ktest` и `lumi` подключают `intel-hda` +
  `hda-output` с `-audiodev wav`; ktest проверяет на хосте тон 440 Гц в WAV
  (`check_audio`). `tools/run-qemu.sh` — `hda-duplex` с `dsound` в Windows
  (в Linux `VELORA_AUDIO`, по умолчанию `pa`).
- Обновление системы (ветка `velora-update`, D64): `velora update`
  (`--check`, `--from DIR`, `--yes`), `velora back --list`, `velora back
  ВЕРСИЯ`. Логика — `libc/update` (`velora-update`: релизы GitHub,
  подписанный манифест, меню из двух записей в одном секторе, порядок
  записи; тест с обрывом питания после каждой записи), программа —
  `userland/velora` (rustls + RustCrypto, флаги `--cfg *_force_soft` в
  RUSTFLAGS программ). Слоты `/boot/a|b/{velora,system.tar}` на ESP; ядро с
  `velora.slot=X` монтирует `bin` и `usr` из `system.tar`; `/dev/cmdline`.
  Открытый ключ — `keys/velora-release.pub`, закрытый только в секрете
  `VELORA_SIGNING_KEY`; `tools/mkupdate` подписывает в `release.yml` и
  проверяет, что ключ совпадает. Свои ключи root — `/etc/velora/update-keys`.
  Тест QEMU `update`. Лицензии TLS — `docs/licenses/TLS-CRATES.txt`.
- Картинки в терминале Lumi (ветка `lumi-term-images`, D65): `pty`
  CELL_SIZE (2) — размер ячейки от терминала; `lumi/src/vt.rs` разбирает
  Kitty парсером консоли, куски картинки хранятся в ячейках
  (`Cell::img`); velofetch в Lumi показывает логотип картинкой, тест
  `lumi` ждёт `lumi: terminal image`. CI проверяет `tools/run-qemu.sh`
  (`tools/check-run-qemu.sh`: `-no-reboot`, разрешение, без растягивания).
- Сеть и Wi-Fi (ветка `net-manager`, D63): служба в ядре — crate
  `kernel/netman` (`velora-netman`, `Manager`, `Radio`, `FakeRadio`,
  `Status`) и `kernel/src/netman.rs`; текст `/dev/netctl` (поля через
  табуляцию; команды `scan`, `connect`, `disconnect`, `forget`,
  `airplane`, `fake`); сохранённые сети — `/etc/velora/wifi.conf`
  (пишет поток `netman`). Тестовый режим — `velora.wifi=fake` или
  `echo fake 1 > /dev/netctl` (пароли: Velora Home — velora123, Lumi
  Office — lumi2026). Карты Intel — `drivers/iwlwifi` и
  `kernel/src/drivers/iwlwifi.rs`: находятся и сбрасываются; загрузка
  прошивки, 802.11 и WPA2 — NOT IMPLEMENTED, на железе не проверено
  (`docs/hardware-compat.md`). Прошивка в образ — `VELORA_WIFI_FIRMWARE=1
  ./build.sh` (`tools/fetch-firmware.sh`). Lumi: окошко сети
  (`lumi/src/netpop.rs`, тест `the_network_window_connects_to_wifi`,
  `Desktop::network_rows`/`network_button`), раздел «Сеть» в Настройках.
  Снимки окошек звука и сети — пример `screens`, кадры 23–26. Id строк
  боковой панели Настроек — 600 и выше (раньше 10 + i совпадал с id
  страниц).
- Снимки: `docs/design/lumi-screens/1920x1080/08`, `12`–`22`; PPM из
  примера `screens` переводятся в PNG функцией `write_png` из
  `tests/qemu_run.py`.

Известные ограничения, которые стоит закрыть в первую очередь (подробно —
в известных проблемах `docs/releases/v0.10.0.md` и прошлых версий):
сигналов и фоновых заданий нет; одна блокировка VFS и опрос дисков
(D21, D25); группировки транзакций VeloraFS нет (D26); у TCP нет сборки
сегментов не по порядку и управления перегрузкой (D37); нет DNS; нет
`mount`/`umount` для программ; только UEFI.

Как устроено: `docs/architecture.md`, `docs/velorafs.md`,
`docs/network.md`, `docs/hardware.md`, `installer/README.md`. Пароль
Live-образа по умолчанию `velora`. Тесты QEMU: `ktest` (две загрузки),
`boot` (вход, команды, редактор Plume, кнопка питания через `system_powerdown`; `--timeout 300`), `net` (DHCP,
ping, TCP с хостом), `usb` (загрузка `velora-usb.img` как USB-накопителя
на xHCI, без HPET, диск загрузки не стирается, `reboot`), `install` (установка, загрузка с диска, сохранение
файлов), `gui` (стартовое меню, все экраны графического установщика со
снимками, установка, загрузка с диска; `--resolution`, `--screens-only`,
`--disk-type virtio|sata|nvme`, `--reinstall` — ещё раз Live-образ с
установленным диском, установка поверх подключённых разделов и вход),
`clicks` (каждый элемент установщика щёлкается планшетом через QMP, нужен
`velora-uitest.iso`), `fps` (счётчик кадров в 1920x1080: указатель,
наведение, смена экранов; проверяет MSI-X и частоту чтения указателя,
`--xhci-polled` — опрос без MSI).
ktest после каждой загрузки читает на хосте журнал паники
(`velora-fsck --cat`). Решения D1–D65. Тест `lumi` (Live-образ, пункт 3:
вход, меню по Super, терминал, Plume, журнал Lumi, перезапуск Lumi после
падения, кнопка питания; снимки в
`build/logs/lumi-*.png`, вывод команд терминала проверяется через
`> /dev/console`); тест `gui` после установки входит через экран Lumi;
`lumiperf` — замеры Lumi (память и процессор в покое, кадры при
перетаскивании окна, память после 50 окон). Тест `net` идёт на e1000 (`VELORA_NET_NIC=e1000e` — 82574L) с DNS- и HTTP-серверами на хосте. ktest подключает qemu-xhci с usb-kbd, usb-mouse и usb-storage (образ флешки собирает `mkusb`); после каждой загрузки хост читает `usb.txt` с флешки. Все тесты QEMU идут с `-smp 4` (`VELORA_SMP` меняет число). В тестовой сборке BKL ведёт журнал операций и сторож: процессор, ждущий её больше 30 с, печатает журнал всех процессоров и где был владелец (через NMI).

Особенности SMP, найденные после v0.16.0: ждущий BKL процессор поднимает
приоритет задач через CR8 (не через регистр TPR в APIC: под WHPX такая
запись не держится, и загрузка зависала, #45; тест `smp::task_priority_sticks`).
Потоки ядра, которые вычисляют не блокируясь, держат BKL между тиками (D43),
поэтому счётчики теста `kernel_threads_are_preempted` закреплены за
процессором 0. Тест параллельности проверяет общую работу программ (#43):
в CI виртуальные процессоры делят ядра хоста. Если тест ядра в CI упал,
артефакт `kernel-elf` содержит точную сборку для `llvm-objdump --syms`.

Запуск вручную: `tools/run-qemu.sh` (окно QEMU GTK 1920x1080, 4 процессора,
usb-tablet — мышь без захвата; диск `build/run-disk.img`, создаётся через
`qemu-img`; `--resolution WxH`, `--disk virtio|sata|nvme`, `--fresh-disk`,
`--display sdl`, `--full-screen`, `--disk-only`). Скрипт сначала проверяет,
что WHPX (Windows) или KVM (Linux) запускается; если нет — предупреждает и
берёт TCG. Окно GTK обновляется с частотой монитора, окно SDL — раз в
30 мс (около 33 кадров в секунду). Оба окна в Windows не растягиваются при
масштабе экрана больше 100% (GTK сам, SDL через
`SDL_WINDOWS_DPI_AWARENESS=permonitorv2` для процесса QEMU).
Под WHPX перезапуск машины вешает QEMU (и `system_reset` из монитора, и с
одним процессором; под TCG работает). Поэтому скрипт запускает QEMU с
`-no-reboot` и после перезагрузки системы запускает его снова; после
установки — уже без ISO.
Тесты QEMU под WHPX: `VELORA_ACCEL="whpx,kernel-irqchip=off"
VELORA_QEMU_EXTRA="-cpu qemu64"`.

Открытые issues:
- **#19** — с QEMU 8.2 (Ubuntu 24.04) virtio-blk не получает ответов. С QEMU 9.1
  и 11.1 работает. Причина не найдена, факты собраны в issue. Из-за этого CI
  и сборка релиза идут в контейнере Fedora 41.
- **#12** — actions/checkout@v4 и upload-artifact@v4 используют устаревший Node 20.
- Issues #8–#10 — будущие этапы.

## Правила проекта

### Безопасность компьютера разработчика

- Работать только внутри папки репозитория.
- Ничего не менять в системе: не устанавливать системные пакеты, не
  использовать sudo и права администратора, не менять настройки,
  переменные окружения, загрузчик и разделы.
- Никогда не обращаться к реальным дискам (`/dev/sd*`, `/dev/nvme*`,
  `\\.\PhysicalDrive*` и т. п.). Все диски для тестов — только
  файлы-образы в папке проекта. Образ для флешки собирается только как
  файл; записывает его на флешку сам пользователь.
- Если для работы чего-то не хватает — остановиться и спросить.

### GitHub-процесс

- `main` защищена: изменения только через Pull Request, нужна зелёная проверка
  «build and test» (правило действует и для администратора). Прямой push в
  `main` запрещён.
- Каждый этап делается в своей ветке `stage-N-<slug>` и закрывает свой issue
  (`Closes #N` в описании PR). Прочие изменения — тоже в отдельных ветках.
- Коммиты маленькие, на английском, в формате `area: what changed`,
  например `kernel: add page frame allocator`. В конце каждого коммита строка
  `Co-Authored-By: ...`, которую задаёт среда.
- Описание PR содержит три раздела: что сделано, как проверено, что осталось.
- Найденные ошибки оформляются как issues с меткой `bug`, даже если
  исправлены в том же PR.
- PR вливается merge-коммитом (`gh pr merge --merge`) только при зелёном CI.
- После этапа ставится тег `vX.Y.0` (этап N → v0.N.0). Workflow `release.yml`
  прогоняет тесты, собирает `velora.iso` и `velora.iso.sha256` и создаёт
  релиз из `docs/releases/vX.Y.Z.md`. Этот файл должен быть в `main` до тега.
- Для коммитов используется адрес `218248768+vovokakX@users.noreply.github.com`,
  личная почта в истории не появляется.

### Тексты

- README, CHANGELOG, описания PR и issues, заметки к релизам — на двух языках
  в одном тексте: сначала русский, затем английский.
- Код, комментарии в коде и сообщения коммитов — только на английском.
- Стиль: коротко, по делу, только факты. Без эмодзи, без рекламных слов
  («революционный», «мощный», «seamless», «blazing fast»), без восклицаний.
- Шаблон релиза (обязательный, без вступлений и дополнительных разделов):

  ```
  ## Velora OS vX.Y.Z
  ### Что нового
  - ...
  ### Исправления
  - ...
  ### Известные проблемы
  - ...
  ---
  ### What's new
  - ...
  ### Fixes
  - ...
  ### Known issues
  - ...
  ```
  То же содержимое добавляется в `CHANGELOG.md` под заголовком `## [X.Y.Z] — дата`.
- Не заменять реализацию заглушками без явной пометки: в коде
  `// NOT IMPLEMENTED: ...` (или комментарий «NOT IMPLEMENTED» в doc-комментарии),
  в PR и в известных проблемах.
- Проблемы описываются честно: если что-то не получилось или причина не
  найдена, так и пишется.

### Лицензии

- Проект: **GPL-3.0-or-later** (`LICENSE` в корне). Ядро, драйверы, инструменты,
  программы.
- vlibc (`libc/vlibc`): **LGPL-3.0-or-later** (`libc/vlibc/LICENSE`), чтобы
  программы с любой лицензией могли с ней компоноваться. Крейты, код которых
  входит в vlibc, тоже LGPL-3.0-or-later: `kernel/abi` (velora-abi) и
  `kernel/mm` (velora-mm). LGPL совместима с GPL, поэтому ядро, которое их
  использует, остаётся под GPL.
- Сторонние компоненты: Limine (BSD-2, скачивается при сборке с проверкой
  SHA-256), шрифт Spleen (BSD-2), шрифты Inter и JetBrains Mono (OFL 1.1,
  скачиваются при сборке с проверкой SHA-256, в образ идут подмножества) и
  crate fontdue с зависимостями (MIT/Zlib, D47). Список — `docs/third-party.md`, тексты
  лицензий — `docs/licenses/` и `/licenses` в ISO. Новый сторонний код
  добавляется только с совместимой лицензией и записью в этих местах.
- В репозиторий не попадают ключи, пароли, собранные образы и прочие бинарные
  файлы (кроме изображений для документации).

## Сборка и тесты

Нужно: rustup (версия закреплена в `rust-toolchain.toml`, сейчас 1.100.0),
curl, unzip, sha256sum, bash, Python 3, QEMU с прошивкой OVMF. Работает в Linux
и в Windows (Git Bash; QEMU в `C:\Program Files\qemu`, его нужно добавить в
PATH для тестов).

```sh
./build.sh           # velora.iso: ядро + программы + initramfs + Limine
./build.sh --test    # velora-test.iso: ядро с тестами (feature ktest)
./test.sh            # юнит-тесты на хосте, тесты ядра в QEMU, тест загрузки
./test.sh --host     # только юнит-тесты на хосте
python tests/qemu_run.py ktest --timestamps   # один прогон тестов ядра
python tests/qemu_run.py boot                 # загрузка, вход, сценарий команд, shutdown
python tests/qemu_run.py net                  # DHCP, ping, TCP с сервером на хосте
python tests/qemu_run.py install              # установка, загрузка с диска, файлы сохраняются
python tests/qemu_run.py update               # установка, подписанное обновление с флешки, загрузка из слота
python tests/qemu_run.py lumi                 # Lumi: вход, меню, терминал, Plume, журнал, перезапуск после падения
python tests/qemu_run.py lumiperf --resolution 1920x1080 --memory 512M   # замеры Lumi
cargo run --release -p velora-lumi --example bench     # время кадров Lumi на хосте
cargo run --release -p velora-lumi --example screens -- OUT 1920x1080 dark   # снимки Lumi
```

Перед PR (то же проверяет CI):

```sh
cargo fmt --all && (cd userland && cargo fmt --all)
cargo clippy --workspace --exclude velora-kernel --all-targets -- -D warnings
cargo clippy -p velora-kernel --target x86_64-unknown-none -- -D warnings
cargo clippy -p velora-kernel --target x86_64-unknown-none --features ktest -- -D warnings
(cd userland && CARGO_TARGET_DIR=../target/user \
  RUSTFLAGS='-C relocation-model=static -C force-frame-pointers=yes --cfg polyval_force_soft --cfg aes_force_soft --cfg poly1305_force_soft --cfg chacha20_force_soft --cfg sha2_force_soft --cfg curve25519_dalek_backend="serial"' \
  cargo clippy --target x86_64-unknown-none -- -D warnings)
./test.sh
```

Как устроены тесты:
- Юнит-тесты на хосте — в аппаратно-независимых crate (`kernel/mm`,
  `kernel/acpi`, `kernel/abi`, `kernel/exe`, `drivers/*`, `fs/*`, `tools/*`).
  Логику, которую можно проверить без железа, выносить именно туда.
  Любая файловая система должна проходить `velora_vfs::conformance::run`;
  для тестов дисков есть `velora_vfs::MemDisk` (кеш записи, обрыв питания).
- Тесты ядра — функции в `kernel/src/ktest/`, список в `ktest/mod.rs`. Они
  запускаются в QEMU, результат передаётся через `isa-debug-exit` (33 —
  успех). Последний шаг — намеренная паника, которая проверяет отчёт о панике.
- `/bin/vtest` проверяет vlibc и системные вызовы из режима пользователя.
- Режим `boot` в `tests/qemu_run.py` вводит текст через монитор QEMU
  (`sendkey`, таблица `KEY_NAMES`): вход, команды vsh, Tab, история,
  Ctrl+C, выход, вход root и `shutdown`. Вывод ищется только после
  предыдущего шага (класс `Session`), поэтому маркеры должны отличаться от
  набранного текста (например, `X=abc; echo $X$X` → `abcabc`).
- `tests/qemu_run.py`: в режиме `ktest` подключает три диска (virtio-blk,
  AHCI, NVMe) с метками и чистый диск на 128 МиБ для файловых систем и
  загружает тестовое ядро дважды (D28). После каждой загрузки проверяет
  записи на дисках и тома программой `velora-fsck` (и `fsck.fat`, если он
  установлен; в CI он есть). Через монитор QEMU нажимает клавиши. Переменные окружения: `QEMU`, `OVMF_CODE`,
  `OVMF_VARS`, `VELORA_ACCEL`, `VELORA_QEMU_EXTRA` (доп. аргументы, например
  `-trace virtio*`), `VELORA_VIRTIO_OPTS`.
- CI (`.github/workflows/ci.yml`) работает в контейнере Fedora 41 (QEMU 9.1,
  KVM). Раннеры бывают и на Intel, и на AMD — поведение может отличаться
  (так нашли #20).

Отладка: адреса из отчёта о панике переводятся в функции через
`llvm-objdump`/`llvm-addr2line` из компонента `llvm-tools`
(`rustup component add llvm-tools`) по файлу
`target/x86_64-unknown-none/release/velora` — той же сборки, что дала отчёт.

### Экономия времени на тестах

Соблюдать во всех задачах:

- Локально запускать только тесты, связанные с тем, что сейчас меняется.
  Полный набор (`./test.sh`) локально не гонять: его прогоняет CI на
  GitHub при открытии PR.
- Если тест упал — не больше двух попыток исправить и перезапустить.
  Не получилось после двух — остановиться, описать проблему и что
  пробовали, и спросить владельца, что делать дальше.
- Не писать много однотипных тестов: на новую функцию — 1–2 теста на
  основной сценарий и самый вероятный сбой.
- Долгие тесты в QEMU (полная установка, перезагрузка) запускать только
  в конце задачи, один раз, а не после каждой правки.

## Устройство репозитория

```
boot/        конфигурация Limine
kernel/      ядро (arch, boot, console, mm, sched, syscall, drivers, exec, ...)
kernel/mm, kernel/acpi, kernel/abi, kernel/exe, kernel/net, kernel/gfx, kernel/tty   библиотеки ядра с тестами на хосте
assets/      логотип Velora (velofetch встраивает его при сборке), указатели мыши (assets/cursors), картинки обоев (assets/wallpapers)
lumi/        velora-lumi: графическая оболочка Lumi (тесты и снимки на хосте)
kernel/src/fs  VFS в ядре: монтирование, tarfs, devfs, каналы, дескрипторы
drivers/     аппаратно-независимые части драйверов (input, pci, rtc, usb)
fs/          vfs (интерфейс, монтирование, MemFs, conformance), velorafs,
             fat (FAT16/FAT32), gpt, tar (initramfs)
libc/vlibc   библиотека для программ (LGPL)
libc/auth    SHA-256, PBKDF2, /etc/passwd и /etc/shadow (тесты на хосте)
libc/shell   язык vsh и редактор строки (тесты на хосте)
libc/editor  логика редактора Plume: клавиши, буфер, команды, кадры (тесты на хосте)
libc/dns     запросы и ответы DNS (LGPL, входит в vlibc), libc/http — URL и HTTP для fetch
libc/ui      velora-ui: графика, шрифты, элементы, ввод (тесты на хосте; screen — feature velora)
userland/    отдельный workspace программ (login, vsh, plume, coreutils, hello, vtest, uidemo, start, lumi), свои флаги сборки
tools/       mkiso, mkusb (velora-usb.img), mkinitrd, mkpasswd, kstrip, fsck (velora-fsck, --cat), fontgen, fontsubset, fetch-fonts.sh, run-qemu.sh
installer/   core (velora-install: логика установки), gui (экраны и меню), velora-setup (терминал)
tests/       qemu_run.py, uiclick.py (тест clicks)
docs/        архитектура, карта памяти, системные вызовы, формат VeloraFS, сеть, железо (hardware.md), решения (D1–D65),
             план, сторонние компоненты, заметки к релизам
```

Важные решения записаны в `docs/decisions.md`. Новые решения добавлять туда
же, на двух языках, со следующим номером.
