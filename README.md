# UbiKeyZipper

> **Hardware-encrypted folder compression powered by YubiKey.** Lock your files with military-grade AES-256 encryption — only your YubiKey can unlock them. Touch to encrypt. Touch to decrypt. No passwords to remember, no keys to manage.

[![CI](https://github.com/theleaks/UbiKeyZipper/actions/workflows/ci.yml/badge.svg)](https://github.com/theleaks/UbiKeyZipper/actions/workflows/ci.yml)
[![Release](https://github.com/theleaks/UbiKeyZipper/actions/workflows/release.yml/badge.svg)](https://github.com/theleaks/UbiKeyZipper/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.94+-orange?logo=rust)](https://www.rust-lang.org/)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-green)

## Features

- **Hardware-bound encryption** — AES-256-GCM with keys wrapped by YubiKey RSA-2048
- **Touch required** — Physical touch on YubiKey for every operation
- **PIN protected** — YubiKey PIV PIN required for decryption
- **Backup YubiKey** — Optionally add a second YubiKey for redundancy
- **Multi-threaded compression** — Zstandard with configurable CPU threads (1-22 levels)
- **Tamper-proof** — AES-GCM AAD protects headers against modification
- **Secure memory** — All keys, PINs, and sensitive data zeroized after use
- **Cross-platform** — Windows, macOS, Linux
- **Single binary** — No runtime dependencies, ~7MB

## How It Works

```
Folder → tar → zstd compress → AES-256-GCM encrypt → .ubk file
                                      │
                           Session key wrapped with
                           YubiKey RSA public key
                           (touch required)
```

A random session key is generated per file, encrypted with your YubiKey's RSA public key, and stored in the `.ubk` file. Decryption requires the matching YubiKey (private key never leaves hardware) + PIN + touch.

---

## Quick Start

### 1. Install Prerequisites

<details>
<summary><strong>Windows</strong></summary>

**Rust:**
1. Download and run [rustup-init.exe](https://rustup.rs/)
2. Follow the prompts (default options are fine)
3. Restart your terminal

```powershell
# Verify installation
rustc --version
cargo --version
```

**YubiKey Manager:**
1. Download from [yubico.com/support/download/yubikey-manager](https://www.yubico.com/support/download/yubikey-manager/)
2. Run the installer
3. Both GUI and CLI (`ykman`) will be installed

```powershell
# Verify ykman is accessible
& "C:\Program Files\Yubico\YubiKey Manager\ykman.exe" --version
```

**Smart Card service:** Built-in, no setup needed.

</details>

<details>
<summary><strong>macOS</strong></summary>

**Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

**YubiKey Manager:**
```bash
brew install ykman
```

Or download from [yubico.com/support/download/yubikey-manager](https://www.yubico.com/support/download/yubikey-manager/).

**PC/SC:** Built-in on macOS, no setup needed.

</details>

<details>
<summary><strong>Linux (Ubuntu/Debian)</strong></summary>

**Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

**Build dependencies:**
```bash
sudo apt update
sudo apt install -y build-essential pkg-config libpcsclite-dev
```

**YubiKey Manager:**
```bash
sudo apt install -y yubikey-manager
```

Or via pip:
```bash
pip install yubikey-manager
```

**Smart Card service:**
```bash
sudo apt install -y pcscd
sudo systemctl enable --now pcscd
```

</details>

<details>
<summary><strong>Linux (Fedora/RHEL)</strong></summary>

**Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

**Build dependencies:**
```bash
sudo dnf install -y gcc pkg-config pcsc-lite-devel
```

**YubiKey Manager:**
```bash
sudo dnf install -y yubikey-manager
```

**Smart Card service:**
```bash
sudo dnf install -y pcsc-lite
sudo systemctl enable --now pcscd
```

</details>

<details>
<summary><strong>Linux (Arch)</strong></summary>

**Rust:**
```bash
sudo pacman -S rustup
rustup default stable
```

**Build dependencies & tools:**
```bash
sudo pacman -S base-devel pkg-config pcsclite ccid
sudo systemctl enable --now pcscd
```

**YubiKey Manager:**
```bash
sudo pacman -S yubikey-manager
```

</details>

### 2. Build

```bash
git clone https://github.com/theleaks/UbiKeyZipper.git
cd UbiKeyZipper
cargo build --release
```

| Platform | Binary location |
|----------|----------------|
| Windows  | `target\release\ubikeyzipper.exe` |
| macOS    | `target/release/ubikeyzipper` |
| Linux    | `target/release/ubikeyzipper` |

### 3. Set Up Your YubiKey

Insert your YubiKey and run the following commands **once**:

<details>
<summary><strong>Windows (PowerShell)</strong></summary>

```powershell
# Generate RSA key with mandatory touch
& "C:\Program Files\Yubico\YubiKey Manager\ykman.exe" piv keys generate --algorithm RSA2048 --touch-policy ALWAYS 9d pubkey.pem
# Press Enter for default management key

# Create certificate (enter your PIN when prompted)
& "C:\Program Files\Yubico\YubiKey Manager\ykman.exe" piv certificates generate -s "UbiKeyZipper" 9d pubkey.pem
# Press Enter for default management key, then enter PIN, then touch YubiKey

# Change default PIN (strongly recommended)
& "C:\Program Files\Yubico\YubiKey Manager\ykman.exe" piv access change-pin
# Old PIN: 123456 → enter your new 6-8 digit PIN

# Clean up (key is inside YubiKey now)
Remove-Item pubkey.pem
```

</details>

<details>
<summary><strong>macOS / Linux</strong></summary>

```bash
# Generate RSA key with mandatory touch
ykman piv keys generate --algorithm RSA2048 --touch-policy ALWAYS 9d pubkey.pem
# Press Enter for default management key

# Create certificate (enter your PIN when prompted)
ykman piv certificates generate -s "UbiKeyZipper" 9d pubkey.pem
# Press Enter for default management key, then enter PIN, then touch YubiKey

# Change default PIN (strongly recommended)
ykman piv access change-pin
# Old PIN: 123456 → enter your new 6-8 digit PIN

# Clean up (key is inside YubiKey now)
rm pubkey.pem
```

</details>

> **What happened?** An RSA-2048 key pair was generated inside the YubiKey's secure chip. The private key **never leaves the hardware**. `pubkey.pem` was only needed during setup and can be deleted.

### 4. Run

```bash
# Windows
.\target\release\ubikeyzipper.exe

# macOS / Linux
./target/release/ubikeyzipper
```

---

## Usage

### Encrypt a Folder

1. Click **Select...** and choose a folder
2. Click **Refresh** to detect your YubiKey
3. Select your YubiKey from the dropdown
4. Adjust **CPU Threads** and **Compression Level** as needed
5. Click **Encrypt**
6. Choose where to save the `.ubk` file
7. **Touch your YubiKey** when the LED blinks

### Decrypt a File

1. Switch to the **Decrypt** tab
2. Click **Select .ubk...** and choose your encrypted file
3. Click **Refresh** and select your YubiKey
4. Enter your **PIN**
5. Select an **Export** folder
6. Click **Decrypt & Export**
7. **Touch your YubiKey** when the LED blinks

### Performance Controls

| Control | Range | Default | Description |
|---------|-------|---------|-------------|
| CPU Threads | 1 — max cores | All cores | Number of parallel compression threads |
| Compression Level | 1 — 22 | 7 | 1-3: Fast / 4-10: Balanced / 11-22: Maximum |

Higher compression = smaller file, more time. More threads = faster compression, more CPU usage.

---

## .ubk File Format

```
+----------------------------------+
│ Magic: "UBK\x01"         (4B)   │  Format + version
│ Key slot count            (1B)   │  1 or 2 (with backup)
│ ── Key Slot ──                   │
│   Certificate fingerprint (32B)  │  SHA-256 of YubiKey cert
│   Wrapped key length      (4B)   │  RSA ciphertext size
│   Wrapped AES key         (var)  │  RSA-encrypted session key
│ ── Encrypted Payload ──          │
│   Nonce                   (12B)  │  AES-GCM nonce
│   Ciphertext length       (8B)   │  Payload size
│   Ciphertext              (var)  │  Encrypted zstd-compressed tar
│   Auth tag                (16B)  │  AES-GCM integrity tag
+----------------------------------+
```

Header is authenticated via AES-GCM AAD — any tampering is detected.

---

## Security

| Property | Detail |
|----------|--------|
| Encryption | AES-256-GCM (authenticated) |
| Key wrapping | RSA-2048 via YubiKey PIV hardware |
| Key storage | Private key in YubiKey chip, non-exportable |
| Access control | PIN (6-8 digits) + physical touch |
| Memory | Keys, PINs, plaintext zeroized after use |
| Integrity | AES-GCM AAD over full header |
| RNG | OS CSPRNG (`OsRng`) |

See [SECURITY.md](SECURITY.md) for the full threat model.

### FAQ

**YubiKey lost?** → Files encrypted with it are permanently inaccessible. Use backup YubiKey option.

**`.ubk` file lost?** → Only the encrypted copy is lost. Originals are unaffected.

**`.ubk` tampered?** → Decryption fails with authentication error.

**PIN forgotten?** → YubiKey PIV can be factory reset, but all keys are destroyed.

---

## Architecture

```
src/
├── main.rs                 Entry point
├── app.rs                  App state, egui routing
├── worker.rs               Background encrypt/decrypt thread
├── ui/
│   ├── theme.rs            Dark theme
│   ├── encrypt_tab.rs      Encrypt UI
│   ├── decrypt_tab.rs      Decrypt UI
│   └── widgets.rs          Progress bar, buttons, YubiKey prompt
├── core/
│   ├── archiver.rs         Folder ↔ tar
│   ├── compression.rs      zstd multi-threaded compress/decompress
│   ├── encryption.rs       AES-256-GCM + AAD
│   └── pipeline.rs         Full encrypt/decrypt orchestration
├── yubikey/
│   ├── detect.rs           YubiKey scanning
│   └── piv.rs              PIV cert read, key wrap/unwrap
└── format/
    └── ubk.rs              .ubk binary format
```

## Development

```bash
cargo test                       # 21 tests
cargo clippy -- -D warnings      # Lint
cargo build --release            # Optimized build
```

## License

[MIT](LICENSE)

## Download

Pre-built binaries for every release are available on the [Releases](https://github.com/theleaks/UbiKeyZipper/releases) page:

| Platform | File |
|----------|------|
| Windows x86_64 | `ubikeyzipper-windows-x86_64.zip` |
| macOS x86_64 (Intel) | `ubikeyzipper-macos-x86_64.tar.gz` |
| macOS aarch64 (Apple Silicon) | `ubikeyzipper-macos-aarch64.tar.gz` |
| Linux x86_64 | `ubikeyzipper-linux-x86_64.tar.gz` |

SHA-256 checksums are included with each release.

## Contributing

1. Branch → implement → `cargo test` + `cargo clippy -- -D warnings` → PR

## Acknowledgments

[egui](https://github.com/emilk/egui) · [yubikey.rs](https://github.com/iqlusioninc/yubikey.rs) · [RustCrypto](https://github.com/RustCrypto) · [zstd-rs](https://github.com/gyscos/zstd-rs)
