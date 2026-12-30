use std::io::{StdoutLock, Write};

use anyhow::Ok;
use serde::{Deserialize, Serialize};
use sol::{Body, Handler, Message, main_loop};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Init { node_id: String },
    InitOk,
    Generate,
    GenerateOk { id: String },
}

struct UnqGenNode {
    node_id: String,
    seqid: usize,
}

fn gen_msg_id(seqid: usize, node_id: &str) -> String {
    return format!("{}_{}", seqid, node_id);
}

impl Handler<Kind> for UnqGenNode {
    fn init(message: Message<Kind>, outputlock: &mut StdoutLock) -> anyhow::Result<Self> {
        let node_id;

        let reply = match message.body.kind {
            Kind::Init { node_id: id } => {
                node_id = id;
                Message::new(
                    message.dest,
                    message.src,
                    Body::new(None, message.body.msg_id, Kind::InitOk),
                )
            }
            _ => unreachable!(),
        };

        serde_json::to_writer(&mut *outputlock, &reply)?;
        outputlock.write_all(b"\n")?;
        outputlock.flush()?;
        return Ok(UnqGenNode { node_id, seqid: 0 });
    }

    fn step(
        &mut self,
        message: sol::Message<Kind>,
        outputlock: &mut std::io::StdoutLock,
    ) -> anyhow::Result<()> {
        self.seqid += 1;
        let reply = match message.body.kind {
            Kind::Generate => Message::new(
                message.dest,
                message.src,
                Body::new(
                    None,
                    message.body.msg_id,
                    Kind::GenerateOk {
                        id: gen_msg_id(self.seqid, &self.node_id),
                    },
                ),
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
    main_loop::<Kind, UnqGenNode>()
}
