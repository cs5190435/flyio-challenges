use std::io::{self, StdoutLock};

use anyhow::Context;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Serialize, Deserialize)]
pub struct Message<Kind> {
    pub src: String,
    pub dest: String,
    pub body: Body<Kind>,
}

impl<Kind> Message<Kind> {
    pub fn new(src: String, dest: String, body: Body<Kind>) -> Self {
        Message { src, dest, body }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Body<Kind> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_id: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<usize>,

    #[serde(rename = "type")]
    #[serde(flatten)]
    pub kind: Kind,
}

impl<Kind> Body<Kind> {
    pub fn new(msg_id: Option<usize>, in_reply_to: Option<usize>, kind: Kind) -> Self {
        Body {
            msg_id,
            in_reply_to,
            kind,
        }
    }
}

pub trait Handler<Kind>: Sized {
    fn init(message: Message<Kind>, outputlock: &mut StdoutLock) -> anyhow::Result<Self>;
    fn step(&mut self, message: Message<Kind>, outputlock: &mut StdoutLock) -> anyhow::Result<()>;
}

pub fn main_loop<Kind, N>() -> anyhow::Result<()>
where
    N: Handler<Kind>,
    Message<Kind>: DeserializeOwned,
{
    let stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();

    let mut input_iterator =
        serde_json::Deserializer::from_reader(stdin).into_iter::<Message<Kind>>();

    //first step should always be of init Kind
    let first_message = input_iterator.next().unwrap().unwrap();

    let mut node = N::init(first_message, &mut stdout)
        .expect("First message should always be an Init message");

    while let Some(input) = input_iterator.next() {
        let input_message = input.context("Failed to serialize json message from mealstrom")?;
        node.step(input_message, &mut stdout)
            .context("Message failed")?;
    }

    return Ok(());
}
