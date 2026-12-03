//! iroh-gossip 变更通知通道（元数据广播；真实数据仍走 `cardmind-v2` push 协议）。
//!
//! 链路：
//! 1. 本端保存 → `mark_sync_pending` 触发通知信号 → 广播 `Changed{sender,nonce,ts}`；
//! 2. 对端收到 `Changed` → 广播 `Request{target=sender}` 请求快照；
//! 3. 发送端收到指向自己的 `Request` → 用现有 push 线格式向请求方推全量快照；
//! 4. 请求方接收器 import → `wait_content_revision`/`get_note` 立即可见。
//!
//! gossip 只载元数据（kind + EndpointId + nonce + 时间戳），绝不带笔记明文；
//! `sync_allowed(false)` 时广播与响应推送都被抑制（与主动同步开关语义一致）。

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use bytes::Bytes;
use iroh::Endpoint;
use iroh_gossip::{Event, Gossip, GossipSender, TopicId};
use n0_future::StreamExt;

use crate::kernel::debug_log::{self, LogEvent, LogSink};
use crate::kernel::store::NoteStore;

use super::sync::{CoreState, encode_push_wire, export_core_all};

/// 保存信号 → 广播的去抖窗口：连续多次保存合并为一次 Changed。
const GOSSIP_DEBOUNCE: Duration = Duration::from_millis(50);
/// Request 去重表容量（按「请求方 + nonce」记重；超限整体清空重建）。
const MAX_RESPONDED_NONCES: usize = 256;

/// 变更通知话题（单用户设备域）：固定 32 字节，所有配对设备订阅同一话题。
/// 命名按域分隔："cardmind-sync-notify" + 协议版本 v1（右补 0 凑 32B）。
pub const NOTIFY_TOPIC_BYTES: [u8; 32] = *b"cardmind-sync-notify-v1\0\0\0\0\0\0\0\0\0";

/// 本服务使用的 gossip 话题句柄（供 SyncService/route_incoming 引用）。
pub fn notify_topic() -> TopicId {
    TopicId::from_bytes(NOTIFY_TOPIC_BYTES)
}

const KIND_CHANGED: u8 = 0x01;
const KIND_REQUEST: u8 = 0x02;

/// gossip 通知帧（元数据，定长；无任何笔记内容字段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GossipFrame {
    /// 「我有变更」：sender 是发起方 EndpointId 原始 32 字节。
    Changed {
        sender: [u8; 32],
        nonce: u64,
        ts_ms: u64,
    },
    /// 「请向我推送快照」：target 指定期望响应方（收到 Changed 的 sender）。
    Request {
        target: [u8; 32],
        sender: [u8; 32],
        nonce: u64,
    },
}

/// 编码通知帧为定长字节序列（Changed=49B，Request=73B）。
pub fn encode(frame: &GossipFrame) -> Vec<u8> {
    match frame {
        GossipFrame::Changed {
            sender,
            nonce,
            ts_ms,
        } => {
            let mut buf = Vec::with_capacity(49);
            buf.push(KIND_CHANGED);
            buf.extend_from_slice(sender);
            buf.extend_from_slice(&nonce.to_le_bytes());
            buf.extend_from_slice(&ts_ms.to_le_bytes());
            buf
        }
        GossipFrame::Request {
            target,
            sender,
            nonce,
        } => {
            let mut buf = Vec::with_capacity(73);
            buf.push(KIND_REQUEST);
            buf.extend_from_slice(target);
            buf.extend_from_slice(sender);
            buf.extend_from_slice(&nonce.to_le_bytes());
            buf
        }
    }
}

/// 解码通知帧；坏帧（空/未知 kind/截断）返回 `None`。
pub fn decode(data: &[u8]) -> Option<GossipFrame> {
    match *data.first()? {
        KIND_CHANGED => {
            let sender: [u8; 32] = data.get(1..33)?.try_into().ok()?;
            let nonce = u64::from_le_bytes(data.get(33..41)?.try_into().ok()?);
            let ts_ms = u64::from_le_bytes(data.get(41..49)?.try_into().ok()?);
            Some(GossipFrame::Changed {
                sender,
                nonce,
                ts_ms,
            })
        }
        KIND_REQUEST => {
            let target: [u8; 32] = data.get(1..33)?.try_into().ok()?;
            let sender: [u8; 32] = data.get(33..65)?.try_into().ok()?;
            let nonce = u64::from_le_bytes(data.get(65..73)?.try_into().ok()?);
            Some(GossipFrame::Request {
                target,
                sender,
                nonce,
            })
        }
        _ => None,
    }
}

/// gossip 通知任务句柄（start/stop 幂等管理，与 receiver 同生命周期）。
#[derive(Default)]
pub(crate) struct GossipHandle {
    /// 停止信号（任务在下一次事件/通知前检查）。
    pub cancel: Option<Arc<AtomicBool>>,
    /// 订阅任务的 JoinHandle（stop 时有界等待）。
    pub join: Option<tokio::task::JoinHandle<()>>,
}

/// 本端保存后有变更待广播：原子标志 + Notify（保存路径不阻塞，任务去抖后广播）。
pub(crate) struct GossipSignal {
    pending: AtomicBool,
    notify: tokio::sync::Notify,
}

impl GossipSignal {
    pub fn new() -> Self {
        Self {
            pending: AtomicBool::new(false),
            notify: tokio::sync::Notify::new(),
        }
    }

    /// 保存路径调用：置位并唤醒广播任务（非阻塞）。
    pub(crate) fn signal(&self) {
        self.pending.store(true, Ordering::Release);
        self.notify.notify_one();
    }

    /// 消费标志：有未广播变更则返回 true 并清位。
    fn take(&self) -> bool {
        self.pending.swap(false, Ordering::AcqRel)
    }
}

/// gossip 任务的独立上下文（与 ReceiverContext 同模式：不持有 &SyncService）。
pub(crate) struct GossipTaskContext {
    pub gossip: Gossip,
    pub endpoint: Endpoint,
    pub core: Arc<Mutex<CoreState>>,
    /// 共享待同步集合：NeighborUp 时非空则重播 Changed（mesh 重建后补通知）。
    pub pending_dirty: Arc<Mutex<HashSet<String>>>,
    /// 同步开关（与主服务同一实例）：false 时抑制广播与 Request 响应推送。
    pub sync_allowed: Arc<AtomicBool>,
    /// 配对设备直连 IP 缓存（Request 响应推送直连优先）。
    pub peer_ips: Arc<Mutex<HashMap<String, Vec<String>>>>,
    pub store: NoteStore,
    pub relay_mode: iroh::RelayMode,
    pub log: Arc<dyn LogSink>,
    pub device_id: String,
    pub signal: Arc<GossipSignal>,
    pub cancel: Arc<AtomicBool>,
    /// 订阅后的发送端槽位（配对成功后 join_peers 拉新邻居用）。
    pub sender_slot: Arc<Mutex<Option<GossipSender>>>,
    /// 邻居数（NeighborUp/Down 维护；测试探针）。
    pub neighbor_count: Arc<AtomicU64>,
    /// 已成功发出的 Changed/Request 广播数（测试探针：抑制断言锚点）。
    pub broadcast_count: Arc<AtomicU64>,
}

/// 生成广播 nonce（时间戳 ⊕ 自增扰动，避免 90s 去重窗口吞掉同内容帧）。
fn next_nonce() -> u64 {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_micros() as u64)
        .unwrap_or(0);
    now ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn own_endpoint_id(endpoint: &Endpoint) -> [u8; 32] {
    *endpoint.id().as_bytes()
}

fn gossip_log(ctx: &GossipTaskContext, stage: &str, action: &str, detail: Option<&str>) {
    let mut ev = LogEvent::new("gossip.notify", stage)
        .with_id(&ctx.device_id)
        .with_field("action", action);
    if let Some(d) = detail {
        for kv in d.split(' ') {
            if let Some((k, v)) = kv.split_once('=') {
                ev = ev.with_field(k, v);
            }
        }
    }
    debug_log::emit_to(&ctx.log, ev);
}

/// gossip 通知任务主体：订阅话题 + 事件处理 + 去抖广播。
///
/// - bootstrap 取配对设备 EndpointId；配对晚于 start 的场景由 `join_peers` 补挂。
/// - `Changed`（配对对端）→ 回 `Request{target=原 sender}`；
/// - `Request`（target==self 且请求方已配对）→ 去重后推全量快照（现有线格式）；
/// - `NeighborUp` 且本地有待同步变更 → 重播 `Changed`；
/// - `signal` 触发 → 去抖后广播 `Changed`。
pub(crate) async fn gossip_loop(ctx: GossipTaskContext) {
    let bootstrap: Vec<iroh::EndpointId> = ctx
        .store
        .list_paired_devices()
        .unwrap_or_default()
        .iter()
        .filter_map(|d| d.peer_id.parse().ok())
        .collect();
    let topic = match ctx.gossip.subscribe(notify_topic(), bootstrap).await {
        Ok(t) => t,
        Err(e) => {
            gossip_log(&ctx, "subscribe", "failed", Some(&format!("{e:#}")));
            return;
        }
    };
    let (sender, mut receiver) = topic.split();
    *ctx.sender_slot.lock().unwrap() = Some(sender.clone());
    gossip_log(&ctx, "subscribe", "joined", None);

    // Request 去重按 (请求方, nonce) 精确记重：gossip 投递重复帧时才跳过。
    // 不能用时间窗去重——连续两次保存的合法 Request 间隔可能只有几十毫秒，
    // 按时间窗吞掉会让后一次保存的新快照不再推送（验收 1 的 update 路径必现）。
    let mut responded_nonces: HashSet<(iroh::EndpointId, u64)> = HashSet::new();
    let self_id = own_endpoint_id(&ctx.endpoint);
    let mut debounce = tokio::time::interval(GOSSIP_DEBOUNCE);
    debounce.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        if ctx.cancel.load(Ordering::Relaxed) {
            gossip_log(&ctx, "loop", "stopped", None);
            break;
        }
        tokio::select! {
            biased;
            _ = ctx.signal.notify.notified() => {}
            _ = debounce.tick() => {}
            event = receiver.next() => {
                match event {
                    Some(Ok(Event::Received(msg))) => {
                        handle_received(&ctx, &sender, &msg.content, self_id, &mut responded_nonces).await;
                    }
                    Some(Ok(Event::NeighborUp(_))) => {
                        ctx.neighbor_count.fetch_add(1, Ordering::Release);
                        // mesh 新邻居：有待同步变更则补一次 Changed（对方可能错过）。
                        if !ctx.pending_dirty.lock().unwrap().is_empty() {
                            ctx.signal.signal();
                        }
                    }
                    Some(Ok(Event::NeighborDown(_))) => {
                        ctx.neighbor_count
                            .fetch_update(Ordering::Release, Ordering::Acquire, |n| {
                                Some(n.saturating_sub(1))
                            })
                            .ok();
                    }
                    Some(Ok(Event::Lagged)) => {
                        gossip_log(&ctx, "event", "lagged", None);
                    }
                    Some(Err(e)) => {
                        gossip_log(&ctx, "event", "error", Some(&format!("{e:#}")));
                    }
                    // Event 是 non_exhaustive：未来新增变体一律忽略。
                    Some(Ok(_)) => {}
                    None => {
                        gossip_log(&ctx, "event", "stream_closed", None);
                        break;
                    }
                }
                continue;
            }
        }
        // 信号或去抖拍点：有待广播变更才发（去抖合并连续保存）。
        if ctx.signal.take() {
            broadcast_changed(&ctx, &sender).await;
        }
    }
    drop(receiver);
}

/// 广播 `Changed` 元数据（受同步开关约束；抑制时丢弃信号，恢复后不补发旧信号）。
async fn broadcast_changed(ctx: &GossipTaskContext, sender: &GossipSender) {
    if !ctx.sync_allowed.load(Ordering::Relaxed) {
        gossip_log(ctx, "broadcast", "suppressed", Some("sync_disabled=true"));
        return;
    }
    let frame = GossipFrame::Changed {
        sender: own_endpoint_id(&ctx.endpoint),
        nonce: next_nonce(),
        ts_ms: now_ms(),
    };
    match sender.broadcast(Bytes::from(encode(&frame))).await {
        Ok(()) => {
            ctx.broadcast_count.fetch_add(1, Ordering::Release);
            gossip_log(ctx, "broadcast", "changed_sent", None);
        }
        Err(e) => gossip_log(ctx, "broadcast", "failed", Some(&format!("{e:#}"))),
    }
}

/// 处理收到的通知帧：Changed → 回 Request；Request(target==self) → 推快照。
async fn handle_received(
    ctx: &GossipTaskContext,
    sender: &GossipSender,
    content: &[u8],
    self_id: [u8; 32],
    responded_nonces: &mut HashSet<(iroh::EndpointId, u64)>,
) {
    match decode(content) {
        Some(GossipFrame::Changed {
            sender: peer_bytes, ..
        }) => {
            if peer_bytes == self_id {
                return; // 防御：自己的回环（多订阅场景）。
            }
            if !ctx.sync_allowed.load(Ordering::Relaxed) {
                return; // 开关关闭：连 Request 也不发（主动同步全停）。
            }
            let Ok(peer_id) = iroh::EndpointId::from_bytes(&peer_bytes) else {
                return;
            };
            if !ctx
                .store
                .is_paired_device(&peer_id.to_string())
                .unwrap_or(false)
            {
                return; // 通知域是配对设备：陌生 sender 不触发 Request。
            }
            let frame = GossipFrame::Request {
                target: peer_bytes,
                sender: self_id,
                nonce: next_nonce(),
            };
            match sender.broadcast(Bytes::from(encode(&frame))).await {
                Ok(()) => {
                    ctx.broadcast_count.fetch_add(1, Ordering::Release);
                    gossip_log(ctx, "request", "sent", None);
                }
                Err(e) => gossip_log(ctx, "request", "failed", Some(&format!("{e:#}"))),
            }
        }
        Some(GossipFrame::Request {
            target,
            sender: requester,
            nonce,
        }) => {
            if target != self_id {
                return; // 请求指向别的配对设备（多设备域），与己无关。
            }
            if !ctx.sync_allowed.load(Ordering::Relaxed) {
                return;
            }
            let Ok(requester_id) = iroh::EndpointId::from_bytes(&requester) else {
                return;
            };
            if !ctx
                .store
                .is_paired_device(&requester_id.to_string())
                .unwrap_or(false)
            {
                return; // 未配对请求方不响应推送。
            }
            // 去重：同一 (请求方, nonce) 只响应一次（gossip 重复投递防护），
            // 新 nonce 一律响应——连续保存的合法 Request 不能被时间窗吞掉。
            if !responded_nonces.insert((requester_id, nonce)) {
                return;
            }
            if responded_nonces.len() > MAX_RESPONDED_NONCES {
                responded_nonces.clear();
                responded_nonces.insert((requester_id, nonce));
            }
            respond_push_to(ctx, requester_id).await;
        }
        None => {} // 非本协议帧：忽略。
    }
}

/// 收到「请推送」请求后向请求方推全量快照（复用现有 CARDMIND push 线格式与
/// 直连优先连接策略；不更新 pending_dirty/last_pushed_at——响应式推送不消费
/// 本端待同步语义，其他配对设备的推送节奏不变）。
async fn respond_push_to(ctx: &GossipTaskContext, requester: iroh::EndpointId) {
    let started = Instant::now();
    let outcome: Result<()> = async {
        let wire = {
            let core = ctx.core.lock().unwrap();
            let data = export_core_all(&core)?;
            encode_push_wire(&data)
        };
        let peer_id = requester.to_string();
        let ips = ctx
            .peer_ips
            .lock()
            .unwrap()
            .get(&peer_id)
            .cloned()
            .unwrap_or_default();
        let conn = tokio::time::timeout(
            Duration::from_secs(10),
            connect_prefer_direct(&ctx.endpoint, &ctx.relay_mode, requester, &ips),
        )
        .await
        .context("connect timeout")??;
        let mut send = conn.open_uni().await.context("open uni stream")?;
        send.write_all(&wire).await.context("write snapshot")?;
        send.finish().context("finish uni stream")?;
        // 等对端读完关闭连接，避免未读完即 drop 丢数据。
        tokio::time::timeout(Duration::from_secs(10), conn.closed())
            .await
            .ok();
        Ok(())
    }
    .await;
    match outcome {
        Ok(()) => gossip_log(
            ctx,
            "respond_push",
            "success",
            Some(&format!("duration_ms={}", started.elapsed().as_millis())),
        ),
        Err(e) => gossip_log(ctx, "respond_push", "failed", Some(&format!("{e:#}"))),
    }
}

/// 连接对端：直连 IP 优先，失败退 id-only 地址解析（与主服务
/// `connect_prefer_direct` 同策略；gossip 任务拿不到 &self，此处复刻无锁版）。
async fn connect_prefer_direct(
    endpoint: &Endpoint,
    relay_mode: &iroh::RelayMode,
    node_id: iroh::EndpointId,
    ips: &[String],
) -> Result<iroh::endpoint::Connection> {
    let direct = build_connect_addr(relay_mode, node_id, ips);
    match tokio::time::timeout(
        Duration::from_secs(10),
        endpoint.connect(direct, super::sync::ALPN),
    )
    .await
    {
        Ok(Ok(conn)) => Ok(conn),
        _ => {
            let addr = build_id_only_addr(relay_mode, node_id);
            tokio::time::timeout(
                Duration::from_secs(8),
                endpoint.connect(addr, super::sync::ALPN),
            )
            .await
            .context("id-lookup connect timeout")?
            .context("id-lookup connect failed")
        }
    }
}

fn build_id_only_addr(
    relay_mode: &iroh::RelayMode,
    node_id: iroh::EndpointId,
) -> iroh::EndpointAddr {
    let mut addr = iroh::EndpointAddr::new(node_id);
    let urls: Vec<iroh::RelayUrl> = relay_mode.relay_map().urls();
    if let Some(url) = urls.into_iter().next() {
        addr = addr.with_relay_url(url);
    }
    addr
}

fn build_connect_addr(
    relay_mode: &iroh::RelayMode,
    node_id: iroh::EndpointId,
    ips: &[String],
) -> iroh::EndpointAddr {
    let parsed: Vec<iroh::TransportAddr> = ips
        .iter()
        .filter_map(|ip| ip.parse::<std::net::SocketAddr>().ok())
        .map(iroh::TransportAddr::Ip)
        .collect();
    if parsed.is_empty() {
        build_id_only_addr(relay_mode, node_id)
    } else {
        iroh::EndpointAddr::from_parts(node_id, parsed)
    }
}
