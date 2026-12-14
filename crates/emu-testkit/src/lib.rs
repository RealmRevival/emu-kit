// SPDX-License-Identifier: AGPL-3.0-only

use std::{
    io,
    net::{SocketAddr, TcpListener},
    time::Duration,
};
pub struct Reservation(TcpListener);
impl Reservation {
    pub fn new() -> io::Result<Self> {
        TcpListener::bind("127.0.0.1:0").map(Self)
    }
    pub fn addr(&self) -> SocketAddr {
        self.0.local_addr().unwrap()
    }
}
pub fn assert_released(addrs: &[SocketAddr]) {
    let _listeners: Vec<_> = addrs
        .iter()
        .map(|addr| TcpListener::bind(addr).unwrap_or_else(|e| panic!("{addr} still busy: {e}")))
        .collect();
}
pub async fn bounded<T>(label: &str, limit: Duration, work: impl Future<Output = T>) -> T {
    tokio::time::timeout(limit, work)
        .await
        .unwrap_or_else(|_| panic!("{label} exceeded {limit:?}"))
}
#[test]
fn reservation() {
    let r = Reservation::new().unwrap();
    let addr = r.addr();
    assert!(TcpListener::bind(addr).is_err());
    drop(r);
    assert_released(&[addr]);
}
#[tokio::test]
#[should_panic(expected = "pending exceeded")]
async fn deadline() {
    bounded(
        "pending",
        Duration::from_millis(5),
        std::future::pending::<()>(),
    )
    .await;
}
