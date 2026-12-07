//! Transport for remote layout listings.

use reqwest::blocking::{Client, Response};
use std::time::Duration;

pub(crate) struct Channel {
    client: Client,
}

impl Channel {
    pub(crate) fn open(timeout: Duration) -> Result<Self, reqwest::Error> {
        Client::builder()
            .timeout(timeout)
            .build()
            .map(|client| Channel { client })
    }

    pub(crate) fn list(&self, origin: &str) -> Result<Response, reqwest::Error> {
        self.client.post(origin).send()?.error_for_status()
    }
}