use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_serial::{SerialStream, SerialPortBuilderExt};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};
use std::time::Duration;

#[derive(Clone)]
pub struct SerialController {
    inner: Arc<Mutex<SerialStream>>,
    open: Arc<AtomicBool>,
}

impl SerialController {
    pub async fn new(port: &str, baud: u32) -> Result<Self, anyhow::Error> {
        let builder = tokio_serial::new(port, baud)
            .timeout(Duration::from_millis(500));
        let stream = builder.open_native_async()?;
        info!("Opened serial port {}", port);

        Ok(Self {
            inner: Arc::new(Mutex::new(stream)),
            open: Arc::new(AtomicBool::new(true)),
        })
    }

    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Relaxed)
    }

    pub async fn send_command(&self, cmd: &str) -> Result<(), anyhow::Error> {
        let mut inner = self.inner.lock().await;
        let mut data = cmd.as_bytes().to_vec();
        data.push(b'\n');
        inner.write_all(&data).await?;
        inner.flush().await?;
        info!("Sent serial: {}", cmd);
        Ok(())
    }

    pub fn start_reader(&self) {
        let inner_clone = self.inner.clone();
        let open_flag = self.open.clone();

        tokio::spawn(async move {
            let mut buf = [0u8; 1024];
            let mut line_buf = Vec::new();

            loop {
                let n = {
                    let mut guard = inner_clone.lock().await;
                    match guard.read(&mut buf).await {
                        Ok(n) => n,
                        Err(e) => {
                            error!("Error reading serial: {}", e);
                            open_flag.store(false, Ordering::Relaxed);
                            break;
                        }
                    }
                };

                if n > 0 {
                    for &b in &buf[..n] {
                        if b == b'\n' {
                            if let Ok(line) = String::from_utf8(line_buf.clone()) {
                                info!("Received serial: {}", line.trim());
                            }
                            line_buf.clear();
                        } else if b != b'\r' {
                            line_buf.push(b);
                        }
                    }
                } else {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        });
    }
}
