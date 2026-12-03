//! iroh-gossip 实时推送通知集成测试。
//!
//! 验收语义：
//! 1. 配对双端启动接收器（gossip 订阅随 `start_receiver` 自动挂上）后，A 保存
//!    笔记 → 不经任何手动 push / run_sync_cycle，B 在 10 秒内 import 到新内容。
//!    链路：A 广播 Changed 元数据 → B 收通知回 Request → A 推送快照 → B import。
//! 2. 对端离线时 A 保存不阻塞、不报错（gossip 是增益通道，既有 push 兜底）。
//! 3. `set_sync_allowed(false)` 抑制 gossip 广播；恢复后下一次保存正常通知。
//! 5. 通知帧只含元数据（kind + sender/target + nonce + 时间戳），无笔记明文。

mod common;

use std::time::{Duration, Instant};

use common::{pair_up, rt};
use nsh_app_cardmind::kernel::gossip;
use nsh_app_cardmind::kernel::store::NoteStore;
use nsh_app_cardmind::kernel::sync::SyncService;

/// 端到端预算：保存 → gossip 往返 → push → import，验收 1 给 10 秒上限。
const E2E_TIMEOUT: Duration = Duration::from_secs(10);
/// gossip mesh 双向 NeighborUp 的等待上限（本机 localhost 通常 <1s）。
const MESH_TIMEOUT: Duration = Duration::from_secs(10);
/// 保存返回时延上限（验收 2：<2s，与现状一致）。
const SAVE_LATENCY_LIMIT: Duration = Duration::from_secs(2);

/// 事件等待直到 `cond` 为真；超时返回 false（不 panic，由调用方给出带上下文的断言）。
async fn wait_until(mut cond: impl FnMut() -> bool, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    cond()
}

/// 等两端 gossip 各至少挂上一个邻居（NeighborUp 计数代替 sleep 等 mesh 收敛）。
async fn wait_gossip_mesh(a: &SyncService, b: &SyncService) {
    let ok = wait_until(
        || a.gossip_neighbor_count() > 0 && b.gossip_neighbor_count() > 0,
        MESH_TIMEOUT,
    )
    .await;
    assert!(
        ok,
        "gossip mesh 应在 {MESH_TIMEOUT:?} 内双向成邻（A={} B={}）",
        a.gossip_neighbor_count(),
        b.gossip_neighbor_count()
    );
}

// ━━━ 验收 1：保存即广播 → 对端秒级拿到新内容 ━━━

#[test]
fn save_broadcasts_change_peer_receives_within_10s() {
    rt().block_on(async {
        let (a, a_store, b, b_store) = pair_up(
            SyncService::new().await.unwrap(),
            NoteStore::new(":memory:").unwrap(),
            SyncService::new().await.unwrap(),
            NoteStore::new(":memory:").unwrap(),
        )
        .await;
        a.start_receiver(a_store.clone()).await.unwrap();
        b.start_receiver(b_store.clone()).await.unwrap();
        wait_gossip_mesh(&a, &b).await;

        let start = Instant::now();
        a.create_note("g1".to_string(), "# Gossip\n\n实时通知内容")
            .unwrap();
        // 不调 push_pending / run_sync_cycle：仅靠 gossip 通知链路。
        let ok = wait_until(
            || b.get_note("g1").as_deref() == Some("# Gossip\n\n实时通知内容"),
            E2E_TIMEOUT,
        )
        .await;
        let elapsed = start.elapsed();
        assert!(
            ok,
            "B 应在 {E2E_TIMEOUT:?} 内经 gossip 通知链路拿到笔记（实际 {elapsed:?} 未到）"
        );
        assert!(
            elapsed < E2E_TIMEOUT,
            "端到端延迟应小于 {E2E_TIMEOUT:?}，实际 {elapsed:?}"
        );
        assert!(
            a.gossip_broadcast_count() > 0,
            "A 保存后应至少广播过一次变更通知"
        );

        // update 路径同样触发通知 → B 再次秒级收敛。
        a.update_note("g1", "# Gossip v2\n\n更新后内容").unwrap();
        let ok = wait_until(
            || b.get_note("g1").as_deref() == Some("# Gossip v2\n\n更新后内容"),
            E2E_TIMEOUT,
        )
        .await;
        assert!(ok, "B 应在 {E2E_TIMEOUT:?} 内拿到更新后的内容");
    });
}

// ━━━ 验收 2：对端离线不阻塞保存，恢复后既有通道仍可同步 ━━━

#[test]
fn save_with_offline_peer_does_not_block() {
    rt().block_on(async {
        let (a, a_store, b, b_store) = pair_up(
            SyncService::new().await.unwrap(),
            NoteStore::new(":memory:").unwrap(),
            SyncService::new().await.unwrap(),
            NoteStore::new(":memory:").unwrap(),
        )
        .await;
        // 只有 A 起接收器 + gossip；B 全程离线（receiver 不启动 = 无 gossip 订阅、
        // 不接受 push 连接）。
        a.start_receiver(a_store.clone()).await.unwrap();

        let start = Instant::now();
        a.create_note("off1".to_string(), "离线期保存的笔记")
            .unwrap();
        let save_elapsed = start.elapsed();
        assert!(
            save_elapsed < SAVE_LATENCY_LIMIT,
            "对端离线时保存应在 {SAVE_LATENCY_LIMIT:?} 内返回，实际 {save_elapsed:?}"
        );

        // B 上线后走既有 push 通道仍能拿到（gossip 是增益不是唯一通道）。
        b.start_receiver(b_store.clone()).await.unwrap();
        let results = a.push_pending(&a_store).await;
        assert!(
            results.iter().any(|r| r.ok),
            "B 上线后手动 push 应成功: {results:?}"
        );
        assert_eq!(
            b.get_note("off1").as_deref(),
            Some("离线期保存的笔记"),
            "B 应经既有 push 通道拿到离线期保存的笔记"
        );
    });
}

// ━━━ 验收 3：同步开关抑制 gossip 广播 ━━━

#[test]
fn sync_disabled_suppresses_gossip_notify() {
    rt().block_on(async {
        let (a, a_store, b, b_store) = pair_up(
            SyncService::new().await.unwrap(),
            NoteStore::new(":memory:").unwrap(),
            SyncService::new().await.unwrap(),
            NoteStore::new(":memory:").unwrap(),
        )
        .await;
        a.start_receiver(a_store.clone()).await.unwrap();
        b.start_receiver(b_store.clone()).await.unwrap();
        wait_gossip_mesh(&a, &b).await;

        a.set_sync_allowed(false);
        let broadcasts_before = a.gossip_broadcast_count();
        a.create_note("sup1".to_string(), "开关关闭期保存").unwrap();
        // 给通知任务一个完整的唤醒+处理窗口，确认广播确实被抑制（而不是慢）。
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(
            a.gossip_broadcast_count(),
            broadcasts_before,
            "sync_allowed(false) 时不应广播变更通知"
        );
        assert!(
            b.get_note("sup1").is_none(),
            "开关关闭期保存的笔记不应经 gossip 链路到达 B"
        );

        a.set_sync_allowed(true);
        a.create_note("sup2".to_string(), "开关恢复后保存").unwrap();
        let ok = wait_until(
            || a.gossip_broadcast_count() > broadcasts_before && b.get_note("sup2").is_some(),
            E2E_TIMEOUT,
        )
        .await;
        assert!(ok, "恢复 sync_allowed 后下一次保存应正常广播并送达 B");
    });
}

// ━━━ 验收 5：通知帧只含元数据 ━━━

#[test]
fn gossip_frame_carries_metadata_only() {
    let sender = [7u8; 32];
    let target = [9u8; 32];

    let changed = gossip::encode(&gossip::GossipFrame::Changed {
        sender,
        nonce: 42,
        ts_ms: 1_700_000_000_000,
    });
    let request = gossip::encode(&gossip::GossipFrame::Request {
        target,
        sender,
        nonce: 43,
    });

    // 帧足够小且不含可变长内容字段：Changed=1+32+8+8，Request=1+32+32+8。
    assert_eq!(changed.len(), 49, "Changed 帧应为定长元数据");
    assert_eq!(request.len(), 73, "Request 帧应为定长元数据");

    // 绝无笔记明文：构造一段标题/正文样式的字节序列断言不出现在帧里。
    let plaintext = "SECRET_NOTE_TITLE_机密正文";
    for frame in [&changed, &request] {
        assert!(
            !frame
                .windows(plaintext.len())
                .any(|w| w == plaintext.as_bytes()),
            "通知帧不得包含笔记明文"
        );
    }

    // 编解码往返：kind/identity/nonce 完整还原（对端据此决定 Request 目标）。
    match gossip::decode(&changed) {
        Some(gossip::GossipFrame::Changed {
            sender: s,
            nonce,
            ts_ms,
        }) => {
            assert_eq!(s, sender);
            assert_eq!(nonce, 42);
            assert_eq!(ts_ms, 1_700_000_000_000);
        }
        other => panic!("Changed 帧解码失败: {other:?}"),
    }
    match gossip::decode(&request) {
        Some(gossip::GossipFrame::Request {
            target: t,
            sender: s,
            nonce,
        }) => {
            assert_eq!(t, target);
            assert_eq!(s, sender);
            assert_eq!(nonce, 43);
        }
        other => panic!("Request 帧解码失败: {other:?}"),
    }

    // 坏帧容错：空帧/未知 kind/截断帧一律 None，不 panic。
    assert!(gossip::decode(&[]).is_none());
    assert!(gossip::decode(&[0x7f]).is_none());
    assert!(gossip::decode(&changed[..10]).is_none());
}
