use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct PromptReq {
    pub prompt: String,
}

#[derive(Deserialize)]
pub struct SetPreamble {
    pub preamble: String,
}

#[derive(Deserialize)]
pub struct SetPrompt {
    pub prompt: String,
}
