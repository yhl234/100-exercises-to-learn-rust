// TODO: Convert the implementation to use bounded channels.
use crate::data::{Ticket, TicketDraft};
use crate::store::{TicketId, TicketStore};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TrySendError};

pub mod data;
pub mod store;

#[derive(Clone)]
pub struct TicketStoreClient {
    sender: SyncSender<Command>,
}

impl TicketStoreClient {
    pub fn insert(&self, draft: TicketDraft) -> Result<TicketId, TicketDraft> {
        let (client_sender, client_receiver) = std::sync::mpsc::channel();
        match self.sender.try_send(Command::Insert {
            draft,
            response_channel: client_sender,
        }) {
            Ok(_) => Ok(client_receiver.recv().unwrap()),
            Err(TrySendError::Full(Command::Insert { draft, .. })) => Err(draft),
            Err(_) => panic!(),
        }
    }

    pub fn get(&self, id: TicketId) -> Result<Option<Ticket>, TicketId> {
        let (client_sender, client_receiver) = std::sync::mpsc::channel();
        match self.sender.try_send(Command::Get {
            id,
            response_channel: client_sender,
        }) {
            Ok(_) => Ok(Some(client_receiver.recv().unwrap())),
            Err(TrySendError::Full(Command::Get { id, .. })) => Err(id),
            Err(_) => panic!(),
        }
    }
}

pub fn launch(capacity: usize) -> TicketStoreClient {
    let (sender, receiver) = std::sync::mpsc::sync_channel(capacity);
    std::thread::spawn(move || server(receiver));
    TicketStoreClient { sender }
}

enum Command {
    Insert {
        draft: TicketDraft,
        response_channel: Sender<TicketId>,
    },
    Get {
        id: TicketId,
        response_channel: Sender<Ticket>,
    },
}

pub fn server(receiver: Receiver<Command>) {
    let mut store = TicketStore::new();
    loop {
        match receiver.recv() {
            Ok(Command::Insert {
                draft,
                response_channel,
            }) => {
                let id = store.add_ticket(draft);
                response_channel.send(id).unwrap()
            }
            Ok(Command::Get {
                id,
                response_channel,
            }) => {
                let ticket = store.get(id);
                response_channel.send(ticket.unwrap().clone()).unwrap()
            }
            Err(_) => {
                // There are no more senders, so we can safely break
                // and shut down the server.
                break;
            }
        }
    }
}
