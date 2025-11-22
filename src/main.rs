mod storage;

fn main() -> anyhow::Result<()> {
    let store = storage::Storage::open("data")?;
    let upstream = storage::Upstream::new("another-test", "localhost", "8080");

    store.put_upstream(&upstream)?;

    println!("List of upstreams:");

    for up in store.list_all_upstreams()? {
        println!("{:?}", up)
    }

    Ok(())
}
