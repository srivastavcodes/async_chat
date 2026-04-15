use crate::connection::serve;

use std::sync::Arc;

use async_chat::utils::ChatResult;
use smol::{net, stream::StreamExt};

mod connection;
mod group;
mod group_table;

fn main() -> ChatResult<()> {
    let address = std::env::args().nth(1).expect("Usage: server ADDRESS");

    let chat_group_table = Arc::new(group_table::GroupTable::new());
    smol::block_on(async {
        let listener = net::TcpListener::bind(address).await?;

        let mut new_connections = listener.incoming();
        while let Some(socket_result) = new_connections.next().await {
            let socket = socket_result?;
            let groups = chat_group_table.clone();

            smol::spawn(async {
                log_error(serve(socket, groups).await);
            })
            .detach();
        }
        Ok(())
    })
}

fn log_error(result: ChatResult<()>) {
    if let Err(error) = result {
        eprintln!("Error: {}", error)
    }
}
