use std::net::SocketAddr;

use color_eyre::eyre::Result;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{tcp::OwnedReadHalf, TcpSocket, TcpStream},
    sync::{broadcast, mpsc::UnboundedSender},
    task::JoinHandle,
};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::screens::{error_screen::ErrorScreenData, join::JoinScreenData},
};

use super::message::{ClientMessage, ServerMessage};

pub struct Client {
    handle: JoinHandle<()>,
    server_tx: broadcast::Sender<String>,
}

async fn handle_stream(
    mut stream: OwnedReadHalf,
    action_tx: UnboundedSender<Action>,
) -> Result<()> {
    let mut data = vec![0; 1024];
    loop {
        match stream.read(&mut data).await {
            Ok(n) => {
                if n == 0 {
                    break;
                }

                let msg = String::from_utf8_lossy(&data[..n]).to_string();
                let msg: ServerMessage = serde_json::from_str(&msg)?;

                action_tx.send(Action::ReceivedServerMessage(msg)).ok();
            }
            Err(e) => {
                action_tx
                    .send(Action::ChangeMode(
                        Mode::Error,
                        ModeData::ErrorScreenData(ErrorScreenData {
                            error: e.to_string(),
                        }),
                    ))
                    .ok();
            }
        }
    }
    action_tx
        .send(Action::ChangeMode(
            Mode::Error,
            ModeData::ErrorScreenData(ErrorScreenData {
                error: "Connection to server lost".to_string(),
            }),
        ))
        .ok();
    Ok(())
}

async fn get_stream(address: SocketAddr) -> Result<TcpStream> {
    let socket = TcpSocket::new_v4()?;
    Ok(socket.connect(address).await?)
}

impl Client {
    #[allow(unused)]
    pub fn new(address: SocketAddr, action_tx: UnboundedSender<Action>) -> Self {
        let (server_tx, server_rx) = broadcast::channel::<String>(64);

        let handle = tokio::spawn(async move {
            match get_stream(address).await {
                Ok(stream) => {
                    let (stream_read, mut stream_write) = stream.into_split();

                    let action_tx = action_tx.clone();
                    tokio::spawn(async move {
                        handle_stream(stream_read, action_tx).await.ok();
                    });

                    let mut server_rx = server_rx.resubscribe();
                    tokio::spawn(async move {
                        while let Ok(msg) = server_rx.recv().await {
                            stream_write.write_all(msg.as_bytes()).await.ok();
                        }
                    });
                }
                Err(e) => {
                    action_tx
                        .send(Action::ChangeMode(
                            Mode::Join,
                            ModeData::JoinScreenData(JoinScreenData {
                                error_text: Some(format!("Failed to connect to server: {}", e)),
                            }),
                        ))
                        .ok();
                }
            }
        });

        Self { handle, server_tx }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

impl Client {
    #[allow(unused)]
    pub fn send(&self, msg: ClientMessage) -> Result<()> {
        let msg = serde_json::to_string(&msg)?;
        self.server_tx.send(msg)?;
        Ok(())
    }
}
