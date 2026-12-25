//! Moves messages between the editor and unbounded Tokio channels, so the protocol actor never
//! blocks on the editor.
//!
//! Over stdio, one thread reads messages from standard input and another writes them to standard
//! output, writing answers that are already serialized without building a JSON value. An
//! in-memory `lsp-server` connection is bridged by two threads that move messages between its
//! crossbeam channels and the Tokio channels.

use std::io::{self, Write};
use std::thread;

use lsp_server::{Connection, Message, RequestId, Response};
use serde::Serialize;
use serde_json::value::RawValue;
use thiserror::Error;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, timeout_at};

pub struct Transport {
    incoming: mpsc::UnboundedReceiver<Message>,
    outgoing: mpsc::UnboundedSender<Outgoing>,
    threads: TransportThreads,
}

struct TransportThreads {
    incoming: thread::JoinHandle<io::Result<()>>,
    outgoing: thread::JoinHandle<io::Result<()>>,
}

enum Outgoing {
    Message(Message),
    Response { id: RequestId, result: Box<RawValue> },
}

#[derive(Serialize)]
struct SerializedResponse<'a> {
    jsonrpc: &'static str,
    id: &'a RequestId,
    result: &'a RawValue,
}

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("the stdio threads did not finish before the cleanup deadline")]
    Timeout,
    #[error("a stdio thread panicked")]
    Panicked,
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl Transport {
    /// Reads from standard input and writes to standard output.
    pub fn stdio() -> Transport {
        Transport::connect(
            |incoming_sender| {
                let mut stdin = io::stdin().lock();
                while let Some(message) = Message::read(&mut stdin)? {
                    if !forward(&incoming_sender, message) {
                        break;
                    }
                }
                Ok(())
            },
            |mut outgoing_receiver| {
                let mut stdout = io::stdout().lock();
                while let Some(message) = outgoing_receiver.blocking_recv() {
                    message.write(&mut stdout)?;
                }
                Ok(())
            },
        )
    }

    /// Uses one end of [`Connection::memory`]; the other end plays the editor.
    pub fn memory(connection: Connection) -> Transport {
        let Connection { sender, receiver } = connection;
        Transport::connect(
            move |incoming_sender| {
                for message in receiver {
                    if !forward(&incoming_sender, message) {
                        break;
                    }
                }
                Ok(())
            },
            move |mut outgoing_receiver| {
                while let Some(message) = outgoing_receiver.blocking_recv() {
                    if sender.send(message.into_message()).is_err() {
                        break;
                    }
                }
                Ok(())
            },
        )
    }

    fn connect(
        read: impl FnOnce(mpsc::UnboundedSender<Message>) -> io::Result<()> + Send + 'static,
        write: impl FnOnce(mpsc::UnboundedReceiver<Outgoing>) -> io::Result<()> + Send + 'static,
    ) -> Transport {
        let (incoming_sender, incoming) = mpsc::unbounded_channel();
        let incoming_thread = thread::Builder::new()
            .name("iris-lsp-incoming".to_string())
            .spawn(move || read(incoming_sender))
            .expect("invariant violated: failed to spawn the incoming message thread");

        let (outgoing, outgoing_receiver) = mpsc::unbounded_channel();
        let outgoing_thread = thread::Builder::new()
            .name("iris-lsp-outgoing".to_string())
            .spawn(move || write(outgoing_receiver))
            .expect("invariant violated: failed to spawn the outgoing message thread");

        let threads = TransportThreads { incoming: incoming_thread, outgoing: outgoing_thread };
        Transport { incoming, outgoing, threads }
    }

    /// Returns the next message from the editor, or `None` once the editor's input ended.
    pub(crate) async fn receive(&mut self) -> Option<Message> {
        self.incoming.recv().await
    }

    pub(crate) fn send(&self, message: impl Into<Message>) {
        self.send_outgoing(Outgoing::Message(message.into()));
    }

    pub(crate) fn send_response(&self, id: RequestId, result: Box<RawValue>) {
        self.send_outgoing(Outgoing::Response { id, result });
    }

    fn send_outgoing(&self, outgoing: Outgoing) {
        if self.outgoing.send(outgoing).is_err() {
            tracing::warn!("Dropped a message to the editor after the transport closed");
        }
    }

    /// Flushes queued messages and joins the transport threads.
    ///
    /// Reads and writes on stdio cannot be interrupted, so the joins
    /// run on a separate thread and are abandoned at `deadline`. Unless the editor's input ended
    /// (with `exit` or end of file), the reading threads may be blocked on input that never
    /// arrives; then only the writing side is joined, and process exit ends the rest.
    pub(crate) async fn close(
        self,
        deadline: Instant,
        input_ended: bool,
    ) -> Result<(), TransportError> {
        let Transport { incoming, outgoing, threads } = self;
        drop(outgoing);
        drop(incoming);

        let (joined, result) = oneshot::channel();
        thread::Builder::new()
            .name("iris-lsp-transport-join".to_string())
            .spawn(move || {
                let result =
                    if input_ended { threads.join() } else { join_thread(threads.outgoing) };
                let _ = joined.send(result);
            })
            .map_err(TransportError::Io)?;

        match timeout_at(deadline, result).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(TransportError::Panicked),
            Err(_) => Err(TransportError::Timeout),
        }
    }
}

impl TransportThreads {
    fn join(self) -> Result<(), TransportError> {
        let TransportThreads { incoming, outgoing } = self;
        join_thread(incoming)?;
        join_thread(outgoing)
    }
}

fn join_thread(thread: thread::JoinHandle<io::Result<()>>) -> Result<(), TransportError> {
    let result = thread.join().map_err(|_| TransportError::Panicked)?;
    Ok(result?)
}

/// Forwards a message from the editor, and reports whether to keep reading. Reading stops after
/// `exit`, so an in-memory connection does not hold the reading thread after the session ends.
fn forward(incoming_sender: &mpsc::UnboundedSender<Message>, message: Message) -> bool {
    let exit =
        matches!(&message, Message::Notification(notification) if notification.method == "exit");
    incoming_sender.send(message).is_ok() && !exit
}

impl Outgoing {
    fn write(self, writer: &mut impl Write) -> io::Result<()> {
        let Outgoing::Response { id, result } = self else {
            return self.into_message().write(writer);
        };
        let response = SerializedResponse { jsonrpc: "2.0", id: &id, result: &result };
        let text = serde_json::to_string(&response)?;
        write!(writer, "Content-Length: {}\r\n\r\n", text.len())?;
        writer.write_all(text.as_bytes())?;
        writer.flush()
    }

    fn into_message(self) -> Message {
        match self {
            Outgoing::Message(message) => message,
            Outgoing::Response { id, result } => {
                let result = serde_json::from_str(result.get())
                    .expect("invariant violated: a serialized answer must be valid JSON");
                Message::Response(Response { id, response_result: Ok(result) })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn serialized_answers_are_written_as_lsp_server_writes_responses() {
        for (id, result) in [
            (RequestId::from(7), json!({"items": [{"label": "fromMaybe"}], "isIncomplete": true})),
            (RequestId::from("request".to_string()), json!(null)),
        ] {
            let mut expected = Vec::new();
            let response =
                Response { id: RequestId::clone(&id), response_result: Ok(result.clone()) };
            Message::Response(response).write(&mut expected).unwrap();

            let mut written = Vec::new();
            let result = serde_json::value::to_raw_value(&result).unwrap();
            Outgoing::Response { id, result }.write(&mut written).unwrap();

            assert_eq!(String::from_utf8(written).unwrap(), String::from_utf8(expected).unwrap());
        }
    }
}
