// notsingle -> multi-node broadcast😅

use anyhow::Ok;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sol::{Body, Handler, Message, main_loop};
use std::{
    collections::BTreeSet,
    io::{StdoutLock, Write},
};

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
        messages: BTreeSet<i64>,
    },
    Topology {
        topology: Value,
    },
    TopologyOk,
}

#[derive(Serialize, Deserialize)]
struct BroadcastNode {
    node_id: String,
    node_ids: Vec<String>,
    messages: BTreeSet<i64>,
    neighbors: Vec<String>,
}

impl BroadcastNode {
    fn init_topology(&mut self, topology: &mut Value) {
        let neighbors: Vec<String> = topology[&*self.node_id]
            .take()
            .as_array()
            .expect("This should be list of neighbors")
            .into_iter()
            .map(|x| x.as_str().expect("Unable to get a node as str").to_string())
            .collect();
        self.neighbors = neighbors;
    }

    fn broad_cast_to_neighbors(
        &self,
        message: &Message<Kind>,
        outputlock: &mut StdoutLock,
    ) -> anyhow::Result<()> {
        match message.body.kind {
            Kind::Broadcast {
                message: message_id,
            } => {
                for node in &self.neighbors {
                    let reply = Message::new(
                        self.node_id.clone(),
                        node.clone(),
                        Body::new(
                            message.body.msg_id,
                            None,
                            Kind::Broadcast {
                                message: message_id,
                            },
                        ),
                    );

                    serde_json::to_writer(&mut *outputlock, &reply)?;
                    outputlock.write_all(b"\n")?;
                    outputlock.flush()?;
                }
            }
            _ => unreachable!(),
        }

        return Ok(());
    }
}

impl Handler<Kind> for BroadcastNode {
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
        return Ok(BroadcastNode {
            node_id,
            node_ids,
            messages: BTreeSet::new(),
            neighbors: Vec::new(),
        });
    }

    fn step(
        &mut self,
        message: sol::Message<Kind>,
        outputlock: &mut std::io::StdoutLock,
    ) -> anyhow::Result<()> {
        let reply_option = match message.body.kind {
            Kind::Broadcast { message: messageid } => {
                if self.messages.contains(&messageid) == false {
                    self.messages.insert(messageid);
                    self.broad_cast_to_neighbors(&message, outputlock)?;
                }
                Some(Message::new(
                    message.dest,
                    message.src,
                    Body::new(None, message.body.msg_id, Kind::BroadcastOk),
                ))
            }
            Kind::Read => Some(Message::new(
                message.dest,
                message.src,
                Body::new(
                    None,
                    message.body.msg_id,
                    Kind::ReadOk {
                        messages: self.messages.clone(),
                    },
                ),
            )),
            Kind::Topology { mut topology } => {
                self.init_topology(&mut topology);
                Some(Message::new(
                    message.dest,
                    message.src,
                    Body::new(None, message.body.msg_id, Kind::TopologyOk),
                ))
            }
            Kind::BroadcastOk => None,
            _ => unreachable!(),
        };

        if let Some(reply) = reply_option {
            serde_json::to_writer(&mut *outputlock, &reply)?;
            outputlock.write_all(b"\n")?;
            outputlock.flush()?;
        }
        return Ok(());
    }
}

pub fn main() -> anyhow::Result<()> {
    main_loop::<Kind, BroadcastNode>()?;
    return Ok(());
}
