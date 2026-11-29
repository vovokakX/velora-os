# Ключи / Keys

`velora-release.pub` — открытый ключ Ed25519 (32 байта, hex), которым
система проверяет подпись обновлений (`velora update`, `velora back`).
Закрытый ключ хранится только в секрете GitHub Actions
`VELORA_SIGNING_KEY` и у владельца вне репозитория; в репозиторий он не
попадает. Неподписанные обновления не устанавливаются.

`velora-release.pub` is the Ed25519 public key (32 bytes, hex) the system
checks update signatures with (`velora update`, `velora back`). The private
key is kept only in the GitHub Actions secret `VELORA_SIGNING_KEY` and by
the owner outside the repository; it never enters the repository.
Unsigned updates are not installed.
