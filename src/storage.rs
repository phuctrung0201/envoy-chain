use anyhow::{Ok, Result};
use serde::{Deserialize, Serialize};
use sled::{Db, Tree};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Upstream {
    name: String,
    host: String,
    port: String,
}

impl Upstream {
    pub fn new(name: &str, host: &str, port: &str) -> Self {
        Self {
            name: name.into(),
            host: host.into(),
            port: port.into(),
        }
    }
}

pub struct Storage {
    db: Db,
    upstream_tree: Tree,
}

impl Storage {
    pub fn open(path: &str) -> Result<Self> {
        let db = sled::open(path)?;
        let upstream_tree = db.open_tree("upstream")?;
        Ok(Self { db, upstream_tree })
    }

    pub fn put_upstream(&self, upstream: &Upstream) -> Result<()> {
        let key = upstream.name.as_bytes();
        let value = bincode::serialize(upstream)?;

        self.upstream_tree.insert(key, value)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn list_all_upstreams(&self) -> Result<Vec<Upstream>> {
        let mut out = vec![];

        for res in self.upstream_tree.iter() {
            let (_k, v) = res?;
            let up: Upstream = bincode::deserialize(&v)?;
            out.push(up);
        }
        Ok(out)
    }
}
