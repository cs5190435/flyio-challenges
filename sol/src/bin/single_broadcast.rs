//for single like u reading this code

use anyhow::Ok;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sol::{Body, Handler, Message, main_loop};
use std::io::Write;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum Kind {
    Init {
        node_id: String,
        node_ids: Vec<String>,
    },
    InitOk,
    Broadcast {
        message: i64,
    },
    BroadcastOk,
    Read,
    ReadOk {
        messages: Vec<i64>,
    },
    Topology {
        topology: Value,
    },
    TopologyOk,
}

#[derive(Serialize, Deserialize)]
struct SingleBroadcastNode {
    node_id: String,
    node_ids: Vec<String>,
    messages: Vec<i64>,
}

impl Handler<Kind> for SingleBroadcastNode {
    fn init(
        message: sol::Message<Kind>,
        outputlock: &mut std::io::StdoutLock,
    ) -> anyhow::Result<Self> {
        let node_id;
        let node_ids;

        let reply = match message.body.kind {
            Kind::Init {
                node_id: input_node_id,
                node_ids: input_node_ids,
            } => {
                node_id = input_node_id;
                node_ids = input_node_ids;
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
        return Ok(SingleBroadcastNode {
            node_id,
            node_ids,
            messages: Vec::new(),
        });
    }

    fn step(
        &mut self,
        message: sol::Message<Kind>,
        outputlock: &mut std::io::StdoutLock,
    ) -> anyhow::Result<()> {
        let reply = match message.body.kind {
            Kind::Broadcast { message: messageid } => {
                self.messages.push(messageid);
                Message::new(
                    message.dest,
                    message.src,
                    Body::new(None, message.body.msg_id, Kind::BroadcastOk),
                )
            }
            Kind::Read => Message::new(
                message.dest,
                message.src,
                Body::new(
                    None,
                    message.body.msg_id,
                    Kind::ReadOk {
                        messages: self.messages.clone(),
                    },
                ),
            ),
            Kind::Topology { topology: _ } => Message::new(
                message.dest,
                message.src,
                Body::new(None, message.body.msg_id, Kind::TopologyOk),
            ),
            _ => unreachable!(),
        };

        serde_json::to_writer(&mut *outputlock, &reply)?;
        outputlock.write_all(b"\n")?;
        outputlock.flush()?;
        return Ok(());
    }
}

pub fn main() -> anyhow::Result<()> {
    main_loop::<Kind, SingleBroadcastNode>()?;
    return Ok(());
}
