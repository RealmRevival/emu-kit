// SPDX-License-Identifier: AGPL-3.0-only

use std::{io, time::Duration};
use tokio::{net::TcpListener, task::JoinSet};
/// Release every preceding listener if a bind fails.
pub async fn bind_all<const N: usize>(
    ports: [(&str, &str, u16); N],
) -> io::Result<[TcpListener; N]> {
    let mut listeners = Vec::with_capacity(N);
    for (role, host, port) in ports {
        listeners.push(
            TcpListener::bind((host, port))
                .await
                .map_err(|e| io::Error::new(e.kind(), format!("{role} {host}:{port}: {e}")))?,
        );
    }
    Ok(listeners.try_into().expect("one listener per endpoint"))
}
#[derive(Default, Debug)]
pub struct DrainReport {
    pub failed: usize,
    pub timed_out: bool,
}
/// Signal cancellation before calling. Abort remaining asynchronous tasks after the grace period.
pub async fn drain<T: 'static>(tasks: &mut JoinSet<T>, grace: Duration) -> DrainReport {
    let mut report = DrainReport::default();
    if tokio::time::timeout(grace, async {
        while let Some(result) = tasks.join_next().await {
            if result.is_err() {
                report.failed += 1;
            }
        }
    })
    .await
    .is_err()
    {
        report.timed_out = true;
        tasks.shutdown().await;
    }
    report
}

/// Wait for Ctrl+C, or for stdin EOF as well when `managed` is true (a pipe owned by a launcher
/// closes on Stop or when the launcher exits).
pub async fn shutdown(managed: bool) {
    if managed {
        let (sender, receiver) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
            let _ = sender.send(());
        });
        tokio::select! {
            _ = receiver => {},
            _ = tokio::signal::ctrl_c() => {},
        }
    } else {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[tokio::test]
async fn rollback() {
    let host = "127.0.0.1";
    let busy = TcpListener::bind((host, 0)).await.unwrap();
    let first = TcpListener::bind((host, 0)).await.unwrap();
    let addr = first.local_addr().unwrap();
    drop(first);
    let err = bind_all([
        ("game", host, addr.port()),
        ("status", host, busy.local_addr().unwrap().port()),
    ])
    .await
    .unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::AddrInUse);
    assert!(err.to_string().contains("status"));
    TcpListener::bind(addr).await.unwrap();
}
#[tokio::test]
async fn stalled() {
    let mut tasks = JoinSet::new();
    tasks.spawn(std::future::pending::<()>());
    assert!(drain(&mut tasks, Duration::from_millis(5)).await.timed_out);
    assert!(tasks.is_empty());
}
