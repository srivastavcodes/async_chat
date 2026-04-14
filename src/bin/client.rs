use async_chat::FromClient;
use async_chat::utils::{self, ChatResult};
use smol::{
    Unblock,
    io::{AsyncBufReadExt, AsyncWriteExt},
    stream::StreamExt,
};
use std::sync::Arc;

async fn send_commands(mut to_server: smol::net::TcpStream) -> ChatResult<()> {
    println!(
        "Commnds:\n\
        join GROUP\n\
        post GROUP MESSAGE...\n\
        Type Control-D (on Unix) or \
        Control-Z (on Windows) to close the connection"
    );
    let stdin = Unblock::new(std::io::stdin());
    let mut command_lines = smol::io::BufReader::new(stdin).lines();
    while let Some(command_result) = command_lines.next().await {
        let command = command_result?;
        let request = match parse_command(&command) {
            Some(request) => request,
            None => continue,
        };
        utils::send_as_json(&mut to_server, &request).await?;
        to_server.flush().await?;
    }
    Ok(())
}

/// Parse a line (presumably read from the standard input) as a `Reqeust`.
fn parse_command(line: &str) -> Option<FromClient> {
    let (command, rest) = get_next_token(line)?;
    if command == "post" {
        let (group, rest) = get_next_token(rest)?;
        let msg = rest.trim_start().to_string();
        Some(FromClient::Post {
            group_name: Arc::new(group.to_string()),
            message: Arc::new(msg),
        })
    } else if command == "join" {
        let (group, rest) = get_next_token(rest)?;
        if !rest.trim_start().is_empty() {
            return None;
        }
        Some(FromClient::Join { group_name: Arc::new(group.to_string()) })
    } else {
        eprintln!("Unrecognized command: {:?}", line);
        None
    }
}

/// Given a string `input`, return `Some((token, rest))`, where `token` is the first
/// run of non-whitespace characters in `input`, and `rest` is the rest of the string.
/// If the string contains no non-whitespace characters, return `None`.
fn get_next_token(mut input: &str) -> Option<(&str, &str)> {
    input = input.trim_start();
    if input.is_empty() {
        return None;
    }
    match input.find(char::is_whitespace) {
        Some(space) => Some((&input[0..space], &input[space..])),
        None => Some((input, "")),
    }
}

fn main() {
    println!("client file");
}
