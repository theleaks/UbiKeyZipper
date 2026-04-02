use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct YubiKeyInfo {
    pub serial: u32,
    pub label: String,
}

/// Scan for connected YubiKeys and return their info.
pub fn list_yubikeys() -> Result<Vec<YubiKeyInfo>> {
    let mut keys = Vec::new();

    let mut ctx = yubikey::reader::Context::open()
        .map_err(|e| anyhow::anyhow!("{}", e))
        .context("failed to open PC/SC context — is the smart card service running?")?;

    let readers = ctx
        .iter()
        .map_err(|e| anyhow::anyhow!("{}", e))
        .context("failed to list smart card readers")?;

    for reader in readers {
        let reader_name = reader.name();
        if reader_name.to_lowercase().contains("yubi") {
            match reader.open() {
                Ok(yk) => {
                    let serial = yk.serial().0;
                    keys.push(YubiKeyInfo {
                        serial,
                        label: format!("YubiKey #{}", serial),
                    });
                }
                Err(_) => {
                    keys.push(YubiKeyInfo {
                        serial: 0,
                        label: format!("YubiKey ({})", reader_name),
                    });
                }
            }
        }
    }

    Ok(keys)
}
