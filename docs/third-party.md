# Сторонние компоненты / Third-party components

| Компонент / Component | Версия / Version | Лицензия / License | Как используется / How it is used |
|---|---|---|---|
| Limine | 12.11.1 | BSD-2-Clause | Загрузчик UEFI. Скачивается при сборке, проверяется SHA-256, в репозитории не хранится. / UEFI bootloader; downloaded at build time, verified by SHA-256, not stored in the repo. |
| Spleen 8x16 | 2.3.0 | BSD-2-Clause | Растровый шрифт консоли, преобразован в `kernel/src/console/font_data.rs`. / Console bitmap font, converted into `kernel/src/console/font_data.rs`. |
| Inter (Regular, Medium, SemiBold) | 4.1 | SIL OFL 1.1 | Шрифт графических программ (`velora-ui`). Скачивается при сборке (`tools/fetch-fonts.sh`), проверяется SHA-256, в репозитории не хранится; в образе — `/usr/share/fonts`. / Font of the graphical programs (`velora-ui`); downloaded at build time (`tools/fetch-fonts.sh`), verified by SHA-256, not stored in the repo; in the image under `/usr/share/fonts`. |
| JetBrains Mono (Regular) | 2.304 | SIL OFL 1.1 | Моноширинный шрифт терминала Lumi. В образ идёт подмножество глифов (`tools/fontsubset`, D55), как и для Inter; OFL разрешает изменённые версии, зарезервированных имён у шрифтов нет. / A glyph subset goes into the image (`tools/fontsubset`, D55), as for Inter; the OFL allows modified versions and the fonts have no Reserved Font Names. Скачивается при сборке (`tools/fetch-fonts.sh`), проверяется SHA-256, в репозитории не хранится; в образе — `/usr/share/fonts`. / Monospace font of the Lumi terminal; downloaded at build time (`tools/fetch-fonts.sh`), verified by SHA-256, not stored in the repo; in the image under `/usr/share/fonts`. |
| Прошивка Intel Wi-Fi (linux-firmware, `iwlwifi-*.ucode`) / Intel Wi-Fi firmware | см. `tools/fetch-firmware.sh` / see `tools/fetch-firmware.sh` | Лицензия Intel: распространение в двоичном виде без изменений / Intel licence: redistribution in binary form without modification | Только при `VELORA_WIFI_FIRMWARE=1`: скачивается при сборке, проверяется SHA-256, в репозитории не хранится; в образе — `/lib/firmware/intel/iwlwifi` вместе с текстом лицензии. Драйвер пока только проверяет файл (D63). / Only with `VELORA_WIFI_FIRMWARE=1`: downloaded at build time, verified by SHA-256, not stored in the repo; in the image under `/lib/firmware/intel/iwlwifi` with the licence text. The driver only checks the file for now (D63). |
| fontdue | 0.9.5 | MIT OR Apache-2.0 OR Zlib (используется MIT / used under MIT) | Растеризация TrueType со сглаживанием в `velora-ui`. / Anti-aliased TrueType rasterisation in `velora-ui`. |
| ttf-parser 0.25.1, hashbrown 0.15.5, foldhash 0.1.5, allocator-api2 0.2.22, equivalent 1.0.3, core_maths 0.1.1, libm 0.2.16 | — | MIT, MIT OR Apache-2.0 (используется MIT / used under MIT); foldhash — Zlib | Зависимости fontdue без std. Версии закреплены в `Cargo.lock`, исходники берутся с crates.io. / Dependencies of fontdue without std; versions pinned in `Cargo.lock`, sources from crates.io. |

Тексты лицензий: [docs/licenses/](licenses/) (`INTER.txt`, `JETBRAINS-MONO.txt`, библиотеки Rust —
`RUST-CRATES.txt`). В ISO они лежат в `/licenses` (`inter.txt`, `jetbrains.txt`,
`crates.txt`).

License texts: [docs/licenses/](licenses/) (`INTER.txt`, `JETBRAINS-MONO.txt`; the Rust libraries in
`RUST-CRATES.txt`); in the ISO they are under `/licenses` (`inter.txt`,
`jetbrains.txt`, `crates.txt`).

Остальной код проекта написан для Velora OS и распространяется по
GPL-3.0-or-later.

All other code was written for Velora OS and is licensed under GPL-3.0-or-later.
