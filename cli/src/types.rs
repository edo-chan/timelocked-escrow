#[derive(Clone)]
pub struct Config {
    pub url: String,
    pub web_url: String,
}

impl Config {
    pub fn rpc_url(&self) -> String {
        self.url.clone()
    }

    pub fn web_url(&self) -> String {
        self.web_url.clone()
    }
}
