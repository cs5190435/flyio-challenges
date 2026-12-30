use anyhow::Ok;
use sol::*;
use std::io::{StdoutLock, Write};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Init,
    InitOk,
    Echo { echo: String },
    EchoOk { echo: String },
}

struct EchoNode;

impl Handler<Kind> for EchoNode {
    fn init(message: Message<Kind>, outputlock: &mut StdoutLock) -> anyhow::Result<Self> {
        let reply = match message.body.kind {
            Kind::Init => Message::new(
                message.dest,
                message.src,
                Body::new(None, message.body.msg_id, Kind::InitOk),
            ),
            _ => unreachable!(),
        };

        serde_json::to_writer(&mut *outputlock, &reply)?;
        outputlock.write_all(b"\n")?;
        outputlock.flush()?;
        return Ok(EchoNode {});
    }

    fn step(&mut self, message: Message<Kind>, outputlock: &mut StdoutLock) -> anyhow::Result<()> {
        let reply = match message.body.kind {
            Kind::Echo { echo } => Message::new(
                message.dest,
                message.src,
                Body::new(None, message.body.msg_id, Kind::EchoOk { echo }),
            ),
            _ => unreachable!(),
        };
        serde_json::to_writer(&mut *outputlock, &reply)?;
        outputlock.write_all(b"\n")?;
        outputlock.flush()?;
        return Ok(());
    }
}

fn main() -> anyhow::Result<()> {
    main_loop::<Kind, EchoNode>()?;
    return Ok(());
}
