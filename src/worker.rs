use crate::core::pipeline::{self, EncryptConfig, KeyProvider, Progress};
use crossbeam_channel::{Receiver, Sender};
use std::path::PathBuf;
use std::thread;
use zeroize::{Zeroize, Zeroizing};

#[derive(Debug, Clone)]
pub enum WorkerMessage {
    Progress(Progress),
    Done,
    Error(String),
}

pub enum WorkerCommand {
    Encrypt {
        folder: PathBuf,
        output: PathBuf,
        primary_serial: u32,
        backup_serial: Option<u32>,
        config: EncryptConfig,
    },
    Decrypt {
        ubk_path: PathBuf,
        output_dir: PathBuf,
        serial: u32,
        pin: String,
        num_threads: u32,
    },
}

struct YubiKeyProvider {
    serial: u32,
    fingerprint: [u8; 32],
    public_key: rsa::RsaPublicKey,
    pin: Zeroizing<Vec<u8>>,
}

impl KeyProvider for YubiKeyProvider {
    fn fingerprint(&self) -> [u8; 32] {
        self.fingerprint
    }
    fn wrap_key(&self, session_key: &[u8]) -> anyhow::Result<Vec<u8>> {
        crate::yubikey::piv::wrap_key(&self.public_key, session_key)
    }
    fn unwrap_key(&self, wrapped_key: &[u8]) -> anyhow::Result<Vec<u8>> {
        crate::yubikey::piv::unwrap_key(self.serial, wrapped_key, &self.pin)
    }
}

pub fn spawn_worker() -> (Sender<WorkerCommand>, Receiver<WorkerMessage>) {
    let (cmd_tx, cmd_rx) = crossbeam_channel::unbounded::<WorkerCommand>();
    let (msg_tx, msg_rx) = crossbeam_channel::unbounded::<WorkerMessage>();

    thread::spawn(move || {
        while let Ok(cmd) = cmd_rx.recv() {
            match cmd {
                WorkerCommand::Encrypt {
                    folder,
                    output,
                    primary_serial,
                    backup_serial,
                    config,
                } => {
                    let result = (|| -> anyhow::Result<()> {
                        let (pub_key, fp) =
                            crate::yubikey::piv::read_public_key(primary_serial)?;
                        let primary = YubiKeyProvider {
                            serial: primary_serial,
                            fingerprint: fp,
                            public_key: pub_key,
                            pin: Zeroizing::new(Vec::new()),
                        };

                        let backup = if let Some(bs) = backup_serial {
                            let (bpk, bfp) = crate::yubikey::piv::read_public_key(bs)?;
                            Some(YubiKeyProvider {
                                serial: bs,
                                fingerprint: bfp,
                                public_key: bpk,
                                pin: Zeroizing::new(Vec::new()),
                            })
                        } else {
                            None
                        };

                        let msg_tx_clone = msg_tx.clone();
                        pipeline::encrypt_folder(
                            &folder,
                            &output,
                            &primary,
                            backup.as_ref().map(|b| b as &dyn KeyProvider),
                            &config,
                            |p| {
                                let _ = msg_tx_clone.send(WorkerMessage::Progress(p));
                            },
                        )
                    })();

                    match result {
                        Ok(()) => {
                            crate::core::audit::log_event("ENCRYPT", &format!("folder={} output={}", folder.display(), output.display()));
                            let _ = msg_tx.send(WorkerMessage::Done);
                        }
                        Err(e) => {
                            let _ = msg_tx.send(WorkerMessage::Error(format!("{:#}", e)));
                        }
                    }
                }
                WorkerCommand::Decrypt {
                    ubk_path,
                    output_dir,
                    serial,
                    mut pin,
                    num_threads,
                } => {
                    let result = (|| -> anyhow::Result<()> {
                        let (pub_key, fp) = crate::yubikey::piv::read_public_key(serial)?;
                        let provider = YubiKeyProvider {
                            serial,
                            fingerprint: fp,
                            public_key: pub_key,
                            pin: Zeroizing::new(pin.as_bytes().to_vec()),
                        };
                        pin.zeroize();

                        let msg_tx_clone = msg_tx.clone();
                        pipeline::decrypt_file(&ubk_path, &output_dir, &provider, num_threads, |p| {
                            let _ = msg_tx_clone.send(WorkerMessage::Progress(p));
                        })
                    })();

                    match result {
                        Ok(()) => {
                            crate::core::audit::log_event("DECRYPT", &format!("file={} output={}", ubk_path.display(), output_dir.display()));
                            let _ = msg_tx.send(WorkerMessage::Done);
                        }
                        Err(e) => {
                            let _ = msg_tx.send(WorkerMessage::Error(format!("{:#}", e)));
                        }
                    }
                }
            }
        }
    });

    (cmd_tx, msg_rx)
}
