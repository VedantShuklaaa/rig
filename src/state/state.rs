use rig::message::Message;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;

#[derive(Default)]
pub struct Session {
    pub preamble: String,
    pub history: Vec<Message>,
}

#[derive(Clone)]
pub struct AppState {
    pub session: Arc<Mutex<HashMap<String, Session>>>,
}
