use std::net::SocketAddr;

use tracing::debug;

use color_eyre::eyre::Result;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{
        tcp::{OwnedReadHalf, OwnedWriteHalf},
        TcpListener,
    },
    sync::{
        broadcast::{self, Receiver},
        mpsc::UnboundedSender,
    },
    task::JoinHandle,
};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::screens::error_screen::ErrorScreenData,
};

use super::message::{ClientMessage, ServerMessage};

pub struct Server {
    handle: JoinHandle<()>,
    server_tx: broadcast::Sender<OutgoingMessage>,
}

async fn handle_stream(
    mut stream: OwnedReadHalf,
    action_tx: UnboundedSender<Action>,
    addr: SocketAddr,
) -> Result<()> {
    let mut data = vec![0; 1024];
    loop {
        let n = stream.read(&mut data).await?;
        if n == 0 {
            break;
        }
        let msg = String::from_utf8_lossy(&data[..n]).to_string();
        let msg: ClientMessage = serde_json::from_str(&msg)?;

        action_tx
            .send(Action::ReceivedClientMessage {
                message: msg,
                from: addr,
            })
            .ok();
    }
    action_tx
        .send(Action::ReceivedClientMessage {
            message: ClientMessage::Disconnect,
            from: addr,
        })
        .ok();
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum OutgoingMessageType {
    Broadcast,
    #[allow(unused)]
    BroadcastExcept {
        except: SocketAddr,
    },
    Direct {
        to: SocketAddr,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OutgoingMessage {
    msg: ServerMessage,
    msg_type: OutgoingMessageType,
}

async fn handle_sending(
    server_rx: &mut Receiver<OutgoingMessage>,
    mut stream: OwnedWriteHalf,
    addr: SocketAddr,
) -> Result<()> {
    while let Ok(outgoing_message) = server_rx.recv().await {
        let should_write = match outgoing_message.msg_type {
            OutgoingMessageType::Broadcast => true,
            OutgoingMessageType::BroadcastExcept { except } => addr != except,
            OutgoingMessageType::Direct { to } => addr == to,
        };

        let msg = serde_json::to_string(&outgoing_message.msg)?;

        if should_write {
            stream.write_all(msg.as_bytes()).await?;
        }
    }
    Ok(())
}

impl Server {
    #[allow(unused)]
    pub fn new(port: String, action_tx: UnboundedSender<Action>) -> Self {
        let (server_tx, server_rx) = broadcast::channel::<OutgoingMessage>(64);

        let handle = tokio::spawn(async move {
            // bind to port
            let listener = match TcpListener::bind(format!("0.0.0.0:{}", port)).await {
                Ok(listener) => listener,
                Err(e) => {
                    // could not bind to port, redirect to error screen
                    action_tx
                        .send(Action::ChangeMode(
                            Mode::Error,
                            ModeData::ErrorScreenData(ErrorScreenData {
                                error: format!("Failed to bind to port. {:?}", e.to_string()),
                            }),
                        ))
                        .ok();
                    return;
                }
            };

            loop {
                let Ok((socket, addr)) = listener.accept().await else {
                    continue;
                };

                let (socket_read, mut socket_write) = socket.into_split();

                let action_tx = action_tx.clone();
                tokio::spawn(async move {
                    handle_stream(socket_read, action_tx, addr).await.ok();
                });

                let mut server_rx = server_rx.resubscribe();
                tokio::spawn(async move {
                    handle_sending(&mut server_rx, socket_write, addr)
                        .await
                        .ok();
                });
            }
        });

        Self { handle, server_tx }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

impl Server {
    #[allow(unused)]
    pub fn broadcast(&self, msg: ServerMessage) -> Result<()> {
        debug!("Broadcasting message: {:?}", msg);
        self.server_tx.send(OutgoingMessage {
            msg,
            msg_type: OutgoingMessageType::Broadcast,
        })?;
        Ok(())
    }

    #[allow(unused)]
    pub fn broadcast_except(&self, msg: ServerMessage, except: SocketAddr) -> Result<()> {
        debug!("Broadcasting message: {:?} except {:?}", msg, except);
        self.server_tx.send(OutgoingMessage {
            msg,
            msg_type: OutgoingMessageType::BroadcastExcept { except },
        })?;
        Ok(())
    }

    pub fn send(&self, msg: ServerMessage, to: SocketAddr) -> Result<()> {
        debug!("Sending message: {:?} to {:?}", msg, to);
        self.server_tx.send(OutgoingMessage {
            msg,
            msg_type: OutgoingMessageType::Direct { to },
        })?;
        Ok(())
    }
}
