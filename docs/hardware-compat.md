# Совместимость с оборудованием / Hardware compatibility

## Русский

Что проверено и как. «QEMU» — проверено автоматическими тестами в QEMU
(CI и локально). «Не проверено» — код есть, но на этом оборудовании его
никто не запускал. Подробности о запуске на ПК — [hardware.md](hardware.md).

| Устройство | Драйвер | Состояние |
|---|---|---|
| Проводная сеть virtio-net | `virtio_net` | QEMU |
| Проводная сеть Intel 82540EM, 82545EM, 82574L | `e1000` | QEMU |
| Проводная сеть Intel I217/I218/I219 | `e1000` | не проверено |
| Звук Intel HDA (QEMU `intel-hda` + `hda-duplex`/`hda-output`) | `hda` | QEMU: вывод, громкость, запись в WAV проверяется тестом |
| Звук Intel HDA на ПК (кодеки Realtek, Conexant, IDT) | `hda` | не проверено |
| **Wi-Fi Intel** (7265, 8265, 9260, 9560, AX200, AX201, AX210) | `iwlwifi` | **не проверено на реальном оборудовании.** Драйвер находит карту по PCI, сбрасывает её и проверяет файл прошивки. Загрузка прошивки, поиск сетей, подключение и WPA2 не сделаны (NOT IMPLEMENTED, D63) |
| Wi-Fi: тестовый режим | `netman` (FakeRadio) | QEMU и тесты на хосте: вымышленные сети для проверки интерфейса |

### Wi-Fi

В QEMU нет эмуляции Wi-Fi, поэтому интерфейс Wi-Fi (окошко сети на панели
Lumi, раздел «Сеть» в Настройках, служба `/dev/netctl`) проверен только в
**тестовом режиме** с вымышленными сетями: `velora.wifi=fake` в командной
строке ядра, `echo fake 1 > /dev/netctl` или переключатель «Тестовый режим
Wi-Fi» в Настройках. Пароли тестовых сетей: «Velora Home» — `velora123`,
«Lumi Office» — `lumi2026`; «Cafe Guest» и «Library» открыты.

На ноутбуке с картой Intel система покажет название карты, но сети не
найдёт: драйвер ещё не умеет загружать прошивку в карту. Прошивку можно
положить в образ (`VELORA_WIFI_FIRMWARE=1 ./build.sh`), тогда в журнале
загрузки будет видно, что файл найден и прочитан.

## English

What was tested and how. "QEMU" means tested by automated tests in QEMU
(CI and locally). "Untested" means the code exists but nobody ran it on
that hardware. Running on a PC: [hardware.md](hardware.md).

| Device | Driver | State |
|---|---|---|
| Wired virtio-net | `virtio_net` | QEMU |
| Wired Intel 82540EM, 82545EM, 82574L | `e1000` | QEMU |
| Wired Intel I217/I218/I219 | `e1000` | untested |
| Intel HDA sound (QEMU `intel-hda` + `hda-duplex`/`hda-output`) | `hda` | QEMU: output, volume, a WAV recording checked by a test |
| Intel HDA sound on PCs (Realtek, Conexant, IDT codecs) | `hda` | untested |
| **Intel Wi-Fi** (7265, 8265, 9260, 9560, AX200, AX201, AX210) | `iwlwifi` | **untested on real hardware.** The driver finds the card by PCI id, resets it and checks the firmware file. Uploading the firmware, scanning, connecting and WPA2 are not done (NOT IMPLEMENTED, D63) |
| Wi-Fi test mode | `netman` (FakeRadio) | QEMU and host tests: made-up networks to try the interface |

### Wi-Fi

QEMU emulates no Wi-Fi, so the Wi-Fi interface (the network window on the
Lumi panel, the Network page of Settings, the `/dev/netctl` service) was
tried only in the **test mode** with made-up networks: `velora.wifi=fake`
on the kernel command line, `echo fake 1 > /dev/netctl`, or the "Wi-Fi
test mode" switch in Settings. Passwords of the test networks: "Velora
Home" — `velora123`, "Lumi Office" — `lumi2026`; "Cafe Guest" and
"Library" are open.

On a laptop with an Intel card the system shows the card's name but finds
no networks: the driver cannot upload the firmware to the card yet. The
firmware can be put into the image (`VELORA_WIFI_FIRMWARE=1 ./build.sh`);
the boot log then shows that the file was found and read.
