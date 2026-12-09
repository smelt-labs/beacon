import React, { useEffect, useMemo, useState } from 'react';
import { Link } from 'react-router-dom';
import {
  Activity,
  Bell,
  Edit2,
  ExternalLink,
  Globe,
  LogOut,
  Pause,
  Play,
  Plus,
  Search,
  Settings,
  Trash2,
} from 'lucide-react';
import { apiFetch, clearToken, connectWs } from '../api';
import { Heartbeat, MonitorView, NotificationItem } from '../types';
import { HeartbeatBar } from '../components/HeartbeatBar';
import { MonitorFormModal } from '../components/MonitorFormModal';
import { NotificationsModal } from '../components/NotificationsModal';

interface Props {
  onLogout: () => void;
}

export const DashboardPage: React.FC<Props> = ({ onLogout }) => {
  const [monitors, setMonitors] = useState<MonitorView[]>([]);
  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [search, setSearch] = useState('');
  const [showAddModal, setShowAddModal] = useState(false);
  const [editingMonitor, setEditingMonitor] = useState<MonitorView | null>(null);
  const [showNotifModal, setShowNotifModal] = useState(false);

  const loadData = async () => {
    try {
      const [mRes, nRes] = await Promise.all([
        apiFetch<{ monitors: MonitorView[] }>('/api/monitors'),
        apiFetch<{ notifications: NotificationItem[] }>('/api/notifications'),
      ]);
      setMonitors(mRes.monitors);
      setNotifications(nRes.notifications);
      if (mRes.monitors.length > 0 && selectedId === null) {
        setSelectedId(mRes.monitors[0].id);
      }
    } catch {
      // handled by auth if needed
    }
  };

  useEffect(() => {
    loadData();
    const ws = connectWs((msg) => {
      if (msg.event === 'heartbeat') {
        const hb = msg.data as Heartbeat;
        setMonitors((prev) =>
          prev.map((m) => {
            if (m.id !== hb.monitor_id) return m;
            const updatedBeats = [...m.heartbeats, hb].slice(-50);
            return { ...m, heartbeats: updatedBeats };
          })
        );
      } else if (msg.event === 'monitor_updated' || msg.event === 'monitor_deleted') {
        loadData();
      }
    });
    return () => ws.close();
  }, []);

  const filteredMonitors = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return monitors;
    return monitors.filter(
      (m) =>
        m.name.toLowerCase().includes(q) ||
        (m.url && m.url.toLowerCase().includes(q)) ||
        (m.hostname && m.hostname.toLowerCase().includes(q))
    );
  }, [monitors, search]);

  const selected = useMemo(
    () => monitors.find((m) => m.id === selectedId) ?? null,
    [monitors, selectedId]
  );

  const stats = useMemo(() => {
    let up = 0;
    let down = 0;
    let paused = 0;
    let maintenance = 0;
    for (const m of monitors) {
      if (m.active === 0) {
        paused++;
        continue;
      }
      const last = m.heartbeats[m.heartbeats.length - 1];
      if (!last) continue;
      if (last.status === 1) up++;
      else if (last.status === 0) down++;
      else if (last.status === 3) maintenance++;
    }
    return { up, down, paused, maintenance };
  }, [monitors]);

  const handlePauseResume = async (m: MonitorView) => {
    const endpoint = m.active === 1 ? `/api/monitors/${m.id}/pause` : `/api/monitors/${m.id}/resume`;
    await apiFetch(endpoint, { method: 'POST' });
    loadData();
  };

  const handleDelete = async (m: MonitorView) => {
    if (!confirm(`Delete monitor "${m.name}"?`)) return;
    await apiFetch(`/api/monitors/${m.id}`, { method: 'DELETE' });
    if (selectedId === m.id) setSelectedId(null);
    loadData();
  };

  const getStatusBadge = (m: MonitorView) => {
    if (m.active === 0) {
      return { text: 'PAUSED', cls: 'bg-slate-700 text-slate-300' };
    }
    const last = m.heartbeats[m.heartbeats.length - 1];
    if (!last) return { text: 'PENDING', cls: 'bg-amber-500/20 text-amber-300' };
    if (last.status === 1) return { text: 'UP', cls: 'bg-emerald-500/20 text-emerald-400' };
    if (last.status === 3) return { text: 'MAINT', cls: 'bg-sky-500/20 text-sky-300' };
    if (last.status === 2) return { text: 'PENDING', cls: 'bg-amber-500/20 text-amber-300' };
    return { text: 'DOWN', cls: 'bg-rose-500/20 text-rose-400' };
  };

  return (
    <div className="min-h-screen flex flex-col bg-slate-950 text-slate-100">
      {/* Top Bar */}
      <header className="h-14 border-b border-slate-800 bg-slate-900/80 px-4 flex items-center justify-between shrink-0">
        <div className="flex items-center gap-3">
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-emerald-500/15 text-emerald-400">
            <Activity className="h-5 w-5" />
          </div>
          <span className="font-bold text-lg tracking-tight text-white">Beacon</span>
          <div className="hidden md:flex items-center gap-2 ml-4 text-xs font-medium">
            <span className="rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-emerald-400">
              Up: {stats.up}
            </span>
            <span className="rounded-full bg-rose-500/15 px-2.5 py-0.5 text-rose-400">
              Down: {stats.down}
            </span>
            <span className="rounded-full bg-slate-800 px-2.5 py-0.5 text-slate-400">
              Paused: {stats.paused}
            </span>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <Link
            to="/status/default"
            className="flex items-center gap-1.5 rounded-lg border border-slate-800 bg-slate-950 px-3 py-1.5 text-xs font-medium text-slate-300 hover:border-slate-700 hover:text-white"
          >
            <Globe className="h-3.5 w-3.5 text-emerald-400" />
            <span className="hidden sm:inline">Status Page</span>
          </Link>
          <button
            onClick={() => setShowNotifModal(true)}
            className="flex items-center gap-1.5 rounded-lg border border-slate-800 bg-slate-950 px-3 py-1.5 text-xs font-medium text-slate-300 hover:border-slate-700 hover:text-white"
          >
            <Bell className="h-3.5 w-3.5" />
            <span className="hidden sm:inline">Notifications</span>
          </button>
          <Link
            to="/settings"
            className="flex items-center gap-1.5 rounded-lg border border-slate-800 bg-slate-950 px-3 py-1.5 text-xs font-medium text-slate-300 hover:border-slate-700 hover:text-white"
          >
            <Settings className="h-3.5 w-3.5" />
            <span className="hidden sm:inline">Settings</span>
          </Link>
          <button
            onClick={() => {
              clearToken();
              onLogout();
            }}
            className="flex items-center gap-1.5 rounded-lg border border-slate-800 bg-slate-950 px-3 py-1.5 text-xs font-medium text-slate-400 hover:text-rose-400"
            title="Logout"
          >
            <LogOut className="h-3.5 w-3.5" />
          </button>
        </div>
      </header>

      {/* Main Content */}
      <div className="flex-1 flex flex-col lg:flex-row overflow-hidden">
        {/* Sidebar */}
        <aside className="w-full lg:w-80 xl:w-96 border-b lg:border-b-0 lg:border-r border-slate-800 bg-slate-900/40 flex flex-col shrink-0">
          <div className="p-3 space-y-2.5 border-b border-slate-800">
            <button
              onClick={() => {
                setEditingMonitor(null);
                setShowAddModal(true);
              }}
              className="w-full flex items-center justify-center gap-2 rounded-xl bg-emerald-500 py-2 text-sm font-semibold text-slate-950 hover:bg-emerald-400 transition-colors"
            >
              <Plus className="h-4 w-4" />
              Add New Monitor
            </button>
            <div className="relative">
              <Search className="h-4 w-4 text-slate-500 absolute left-3 top-2.5" />
              <input
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Search monitors..."
                className="w-full rounded-lg border border-slate-800 bg-slate-950 pl-9 pr-3 py-2 text-xs text-white placeholder-slate-500 focus:border-emerald-500 focus:outline-none"
              />
            </div>
          </div>

          <div className="flex-1 overflow-y-auto divide-y divide-slate-800/60 max-h-72 lg:max-h-none">
            {filteredMonitors.length === 0 ? (
              <div className="p-6 text-center text-xs text-slate-500">
                No monitors found. Click "Add New Monitor" to start monitoring.
              </div>
            ) : (
              filteredMonitors.map((m) => {
                const badge = getStatusBadge(m);
                const isSelected = m.id === selectedId;
                return (
                  <button
                    key={m.id}
                    onClick={() => setSelectedId(m.id)}
                    className={`w-full text-left px-4 py-3 transition-colors hover:bg-slate-800/40 ${
                      isSelected ? 'bg-slate-800/70 border-l-2 border-emerald-400' : ''
                    }`}
                  >
                    <div className="flex items-center justify-between mb-1.5">
                      <div className="flex items-center gap-2 min-w-0">
                        <span
                          className={`rounded-full px-2 py-0.5 text-[10px] font-bold ${badge.cls}`}
                        >
                          {badge.text}
                        </span>
                        <span className="font-medium text-sm text-slate-100 truncate">
                          {m.name}
                        </span>
                      </div>
                      <span className="text-xs font-medium text-slate-400 shrink-0 ml-2">
                        {m.uptime_24h.toFixed(1)}%
                      </span>
                    </div>
                    <HeartbeatBar heartbeats={m.heartbeats} maxBeats={24} height="h-3.5" />
                  </button>
                );
              })
            )}
          </div>
        </aside>

        {/* Detail Pane */}
        <main className="flex-1 overflow-y-auto p-6">
          {!selected ? (
            <div className="h-full flex flex-col items-center justify-center text-center text-slate-400">
              <Activity className="h-12 w-12 text-slate-700 mb-3" />
              <h2 className="text-lg font-semibold text-slate-200">Welcome to Beacon</h2>
              <p className="text-sm text-slate-500 max-w-md mt-1">
                Select a monitor from the sidebar or add a new monitor to start tracking uptime,
                latency, and alerts.
              </p>
            </div>
          ) : (
            <div className="max-w-4xl mx-auto space-y-6">
              {/* Header */}
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                <div>
                  <div className="flex items-center gap-3">
                    <h1 className="text-2xl font-bold text-white">{selected.name}</h1>
                    <span
                      className={`rounded-full px-2.5 py-0.5 text-xs font-bold ${
                        getStatusBadge(selected).cls
                      }`}
                    >
                      {getStatusBadge(selected).text}
                    </span>
                  </div>
                  <div className="mt-1 flex items-center gap-2 text-sm text-slate-400">
                    <span className="uppercase text-xs rounded bg-slate-800 px-1.5 py-0.5 text-slate-300">
                      {selected.type}
                    </span>
                    {selected.url && (
                      <a
                        href={selected.url}
                        target="_blank"
                        rel="noreferrer"
                        className="flex items-center gap-1 text-emerald-400 hover:underline truncate"
                      >
                        {selected.url} <ExternalLink className="h-3.5 w-3.5" />
                      </a>
                    )}
                    {selected.hostname && (
                      <span>
                        {selected.hostname}
                        {selected.port ? `:${selected.port}` : ''}
                      </span>
                    )}
                    {selected.type === 'push' && selected.push_token && (
                      <code className="text-xs bg-slate-900 border border-slate-800 rounded px-2 py-0.5 text-emerald-300">
                        /api/push/{selected.push_token}
                      </code>
                    )}
                  </div>
                </div>

                <div className="flex items-center gap-2">
                  <button
                    onClick={() => handlePauseResume(selected)}
                    className="flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-800"
                  >
                    {selected.active === 1 ? (
                      <>
                        <Pause className="h-3.5 w-3.5" /> Pause
                      </>
                    ) : (
                      <>
                        <Play className="h-3.5 w-3.5" /> Resume
                      </>
                    )}
                  </button>
                  <button
                    onClick={() => {
                      setEditingMonitor(selected);
                      setShowAddModal(true);
                    }}
                    className="flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-800"
                  >
                    <Edit2 className="h-3.5 w-3.5" /> Edit
                  </button>
                  <button
                    onClick={() => handleDelete(selected)}
                    className="flex items-center gap-1.5 rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-1.5 text-xs font-medium text-rose-400 hover:bg-rose-500/20"
                  >
                    <Trash2 className="h-3.5 w-3.5" /> Delete
                  </button>
                </div>
              </div>

              {/* Heartbeat Bar Card */}
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-3">
                <div className="flex items-center justify-between text-xs text-slate-400">
                  <span>Recent Heartbeats</span>
                  <span>Check every {selected.interval_secs}s</span>
                </div>
                <HeartbeatBar heartbeats={selected.heartbeats} maxBeats={50} height="h-9" />
              </div>

              {/* Stats Grid */}
              <div className="grid grid-cols-2 sm:grid-cols-4 gap-4">
                <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                  <div className="text-xs text-slate-400">Current Response</div>
                  <div className="mt-1 text-xl font-bold text-white">
                    {selected.heartbeats[selected.heartbeats.length - 1]?.ping !== null &&
                    selected.heartbeats[selected.heartbeats.length - 1]?.ping !== undefined
                      ? `${selected.heartbeats[selected.heartbeats.length - 1].ping} ms`
                      : '—'}
                  </div>
                </div>
                <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                  <div className="text-xs text-slate-400">Avg. Response (24h)</div>
                  <div className="mt-1 text-xl font-bold text-white">
                    {selected.avg_ping !== null ? `${Math.round(selected.avg_ping)} ms` : '—'}
                  </div>
                </div>
                <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                  <div className="text-xs text-slate-400">Uptime (24h)</div>
                  <div className="mt-1 text-xl font-bold text-emerald-400">
                    {selected.uptime_24h.toFixed(2)}%
                  </div>
                </div>
                <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4">
                  <div className="text-xs text-slate-400">Uptime (30d)</div>
                  <div className="mt-1 text-xl font-bold text-emerald-400">
                    {selected.uptime_30d.toFixed(2)}%
                  </div>
                </div>
              </div>

              {/* TLS & Badges */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {selected.tls_info && (
                  <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 space-y-1.5">
                    <div className="flex items-center justify-between">
                      <span className="text-xs font-semibold text-slate-300">TLS Certificate</span>
                      <span
                        className={`rounded-full px-2 py-0.5 text-[10px] font-bold ${
                          selected.tls_info.valid
                            ? 'bg-emerald-500/20 text-emerald-400'
                            : 'bg-rose-500/20 text-rose-400'
                        }`}
                      >
                        {selected.tls_info.days_remaining !== null && selected.tls_info.days_remaining !== undefined
                          ? `${selected.tls_info.days_remaining} days left`
                          : selected.tls_info.valid
                          ? 'Valid'
                          : 'Invalid'}
                      </span>
                    </div>
                    <div className="text-xs text-slate-400 truncate">
                      Issuer: {selected.tls_info.issuer || 'Unknown'}
                    </div>
                    <div className="text-[11px] text-slate-500">
                      Expires: {selected.tls_info.valid_to || 'N/A'}
                    </div>
                  </div>
                )}

                <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-4 space-y-2">
                  <div className="text-xs font-semibold text-slate-300">Status Badges (SVG)</div>
                  <div className="flex flex-wrap items-center gap-2">
                    <img src={`/api/badge/${selected.id}/status`} alt="Status Badge" className="h-5" />
                    <img src={`/api/badge/${selected.id}/uptime`} alt="Uptime Badge" className="h-5" />
                    <img src={`/api/badge/${selected.id}/ping`} alt="Ping Badge" className="h-5" />
                  </div>
                  <div className="text-[11px] text-slate-500 truncate">
                    <code>/api/badge/{selected.id}/status</code>
                  </div>
                </div>
              </div>

              {/* Heartbeat Log Table */}
              <div className="rounded-2xl border border-slate-800 bg-slate-900/60 overflow-hidden">
                <div className="px-5 py-3.5 border-b border-slate-800 text-sm font-semibold text-white">
                  Heartbeat History
                </div>
                <div className="overflow-x-auto">
                  <table className="w-full text-left text-xs">
                    <thead className="bg-slate-950/60 text-slate-400">
                      <tr>
                        <th className="px-5 py-2.5 font-medium">Status</th>
                        <th className="px-5 py-2.5 font-medium">Time (UTC)</th>
                        <th className="px-5 py-2.5 font-medium">Ping</th>
                        <th className="px-5 py-2.5 font-medium">Message</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-800/70">
                      {[...selected.heartbeats]
                        .reverse()
                        .slice(0, 15)
                        .map((hb) => (
                          <tr key={hb.id} className="hover:bg-slate-800/30">
                            <td className="px-5 py-2.5">
                              <span
                                className={`inline-block rounded-full px-2 py-0.5 text-[10px] font-bold ${
                                  hb.status === 1
                                    ? 'bg-emerald-500/20 text-emerald-400'
                                    : hb.status === 2
                                    ? 'bg-amber-500/20 text-amber-300'
                                    : hb.status === 3
                                    ? 'bg-sky-500/20 text-sky-300'
                                    : 'bg-rose-500/20 text-rose-400'
                                }`}
                              >
                                {hb.status === 1
                                  ? 'UP'
                                  : hb.status === 2
                                  ? 'PENDING'
                                  : hb.status === 3
                                  ? 'MAINT'
                                  : 'DOWN'}
                              </span>
                            </td>
                            <td className="px-5 py-2.5 text-slate-300 whitespace-nowrap">
                              {hb.time}
                            </td>
                            <td className="px-5 py-2.5 text-slate-300">
                              {hb.ping !== null ? `${hb.ping} ms` : '—'}
                            </td>
                            <td className="px-5 py-2.5 text-slate-400 max-w-md truncate">
                              {hb.msg}
                            </td>
                          </tr>
                        ))}
                      {selected.heartbeats.length === 0 && (
                        <tr>
                          <td colSpan={4} className="px-5 py-6 text-center text-slate-500">
                            Waiting for first heartbeat...
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          )}
        </main>
      </div>

      {showAddModal && (
        <MonitorFormModal
          monitor={editingMonitor}
          notifications={notifications}
          onClose={() => {
            setShowAddModal(false);
            setEditingMonitor(null);
          }}
          onSaved={loadData}
        />
      )}

      {showNotifModal && (
        <NotificationsModal
          notifications={notifications}
          onClose={() => setShowNotifModal(false)}
          onRefresh={loadData}
        />
      )}
    </div>
  );
};
