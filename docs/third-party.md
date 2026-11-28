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
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT (используется MIT / used under MIT) | TLS 1.2/1.3 для `velora update` (`/bin/velora`, D64). / TLS 1.2/1.3 for `velora update` (`/bin/velora`, D64). |
| rustls-rustcrypto | 0.0.2-alpha | MIT OR Apache-2.0 (используется MIT / used under MIT) | Криптография для rustls на чистом Rust (RustCrypto). Версия alpha, аудита не было. / Pure-Rust crypto provider for rustls (RustCrypto); an alpha without an audit. |
| rustls-webpki 0.102.8 и 0.103.17, untrusted 0.9.0 | — | ISC | Проверка сертификатов. / Certificate verification. |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | Корневые сертификаты Mozilla для проверки серверов. / Mozilla's root certificates. |
| ed25519-dalek 2.2.0, curve25519-dalek 4.1.3, x25519-dalek 2.0.1, subtle 2.6.1 | — | BSD-3-Clause | Проверка подписи обновлений (`velora-update`) и обмен ключами TLS. / Update signature checks (`velora-update`) and TLS key exchange. |
| Крейты RustCrypto и прочие зависимости TLS / RustCrypto crates and other TLS dependencies (aes, aes-gcm, chacha20poly1305, sha2, hmac, hkdf, p256, p384, rsa, ecdsa, der, pkcs8, getrandom, zeroize, ...) | см. / see `docs/licenses/TLS-CRATES.txt` | MIT OR Apache-2.0 (используется MIT / used under MIT); zerocopy — BSD-2-Clause OR Apache-2.0 OR MIT (MIT) | Зависимости rustls-rustcrypto без std. Версии закреплены в `userland/Cargo.lock`, исходники с crates.io. / Dependencies of rustls-rustcrypto without std; versions pinned in `userland/Cargo.lock`, sources from crates.io. |

Тексты лицензий: [docs/licenses/](licenses/) (`INTER.txt`, `JETBRAINS-MONO.txt`, библиотеки Rust —
`RUST-CRATES.txt`, библиотеки TLS — `TLS-CRATES.txt`). В ISO они лежат в `/licenses` (`inter.txt`, `jetbrains.txt`,
`crates.txt`, `tls.txt`).

License texts: [docs/licenses/](licenses/) (`INTER.txt`, `JETBRAINS-MONO.txt`; the Rust libraries in
`RUST-CRATES.txt`, the TLS libraries in `TLS-CRATES.txt`); in the ISO they are under `/licenses` (`inter.txt`,
`jetbrains.txt`, `crates.txt`, `tls.txt`).

Остальной код проекта написан для Velora OS и распространяется по
GPL-3.0-or-later.

All other code was written for Velora OS and is licensed under GPL-3.0-or-later.
