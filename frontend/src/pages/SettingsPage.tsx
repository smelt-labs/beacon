import React, { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { ArrowLeft, Database, Globe, Key, KeyRound, Plus, Trash2 } from 'lucide-react';
import { apiFetch } from '../api';
import { ApiKeyItem, MonitorView, StatusPageConfig } from '../types';

export const SettingsPage: React.FC = () => {
  const [monitors, setMonitors] = useState<MonitorView[]>([]);
  const [pages, setPages] = useState<StatusPageConfig[]>([]);
  const [apiKeys, setApiKeys] = useState<ApiKeyItem[]>([]);
  const [apiKeyName, setApiKeyName] = useState('');
  const [createdKey, setCreatedKey] = useState('');
  const [newSlug, setNewSlug] = useState('');
  const [newTitle, setNewTitle] = useState('');
  const [selectedSlug, setSelectedSlug] = useState('default');
  const [groupName, setGroupName] = useState('Services');
  const [selectedMonitorIds, setSelectedMonitorIds] = useState<number[]>([]);
  const [incidentTitle, setIncidentTitle] = useState('');
  const [incidentContent, setIncidentContent] = useState('');
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [msg, setMsg] = useState('');
  const [err, setErr] = useState('');

  const [twofaEnabled, setTwofaEnabled] = useState(false);
  const [totpSecret, setTotpSecret] = useState('');
  const [totpUri, setTotpUri] = useState('');
  const [totpCode, setTotpCode] = useState('');

  const load = async () => {
    try {
      const [mRes, pRes, kRes, meRes] = await Promise.all([
        apiFetch<{ monitors: MonitorView[] }>('/api/monitors'),
        apiFetch<{ statusPages: StatusPageConfig[] }>('/api/status-pages'),
        apiFetch<{ apiKeys: ApiKeyItem[] }>('/api/api-keys'),
        apiFetch<{ user: { twofa_status: number } }>('/api/auth/me'),
      ]);
      setMonitors(mRes.monitors);
      setPages(pRes.statusPages);
      setApiKeys(kRes.apiKeys);
      setTwofaEnabled(Boolean(meRes.user?.twofa_status));
    } catch (e: any) {
      setErr(e.message);
    }
  };

  useEffect(() => {
    load();
  }, []);

  const handleCreatePage = async (e: React.FormEvent) => {
    e.preventDefault();
    setMsg('');
    setErr('');
    try {
      await apiFetch('/api/status-pages', {
        method: 'POST',
        body: JSON.stringify({ slug: newSlug, title: newTitle }),
      });
      setNewSlug('');
      setNewTitle('');
      setMsg('Status page created!');
      load();
    } catch (e: any) {
      setErr(e.message);
    }
  };

  const handleSaveGroup = async (e: React.FormEvent) => {
    e.preventDefault();
    setMsg('');
    setErr('');
    const page = pages.find((p) => p.slug === selectedSlug);
    if (!page) return;
    try {
      await apiFetch(`/api/status-pages/${selectedSlug}`, {
        method: 'PUT',
        body: JSON.stringify({
          title: page.title,
          groups: [{ name: groupName, monitor_ids: selectedMonitorIds }],
        }),
      });
      setMsg(`Updated monitors on /status/${selectedSlug}`);
    } catch (e: any) {
      setErr(e.message);
    }
  };

  const handlePostIncident = async (e: React.FormEvent) => {
    e.preventDefault();
    setMsg('');
    setErr('');
    try {
      await apiFetch(`/api/status-pages/${selectedSlug}/incidents`, {
        method: 'POST',
        body: JSON.stringify({ title: incidentTitle, content: incidentContent }),
      });
      setIncidentTitle('');
      setIncidentContent('');
      setMsg('Incident posted to status page!');
    } catch (e: any) {
      setErr(e.message);
    }
  };

  const handleChangePassword = async (e: React.FormEvent) => {
    e.preventDefault();
    setMsg('');
    setErr('');
    try {
      await apiFetch('/api/auth/change-password', {
        method: 'POST',
        body: JSON.stringify({
          current_password: currentPassword,
          new_password: newPassword,
        }),
      });
      setCurrentPassword('');
      setNewPassword('');
      setMsg('Password updated successfully!');
    } catch (e: any) {
      setErr(e.message);
    }
  };

  const handleShrinkDb = async () => {
    setMsg('');
    setErr('');
    try {
      await apiFetch('/api/database/shrink', { method: 'POST' });
      setMsg('Database vacuumed successfully!');
    } catch (e: any) {
      setErr(e.message);
    }
  };

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 p-6">
      <div className="max-w-3xl mx-auto space-y-6">
        <div className="flex items-center justify-between">
          <Link
            to="/"
            className="flex items-center gap-2 text-sm text-slate-400 hover:text-white"
          >
            <ArrowLeft className="h-4 w-4" /> Back to Dashboard
          </Link>
          <h1 className="text-xl font-bold text-white">Settings</h1>
        </div>

        {msg && (
          <div className="rounded-lg border border-emerald-500/40 bg-emerald-500/10 px-4 py-2.5 text-sm text-emerald-300">
            {msg}
          </div>
        )}
        {err && (
          <div className="rounded-lg border border-rose-500/40 bg-rose-500/10 px-4 py-2.5 text-sm text-rose-300">
            {err}
          </div>
        )}

        {/* Status Pages Config */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/60 p-6 space-y-5">
          <div className="flex items-center gap-2 text-base font-semibold text-white">
            <Globe className="h-5 w-5 text-emerald-400" />
            Status Pages
          </div>

          <form onSubmit={handleSaveGroup} className="space-y-4">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs text-slate-400 mb-1">Status Page</label>
                <select
                  value={selectedSlug}
                  onChange={(e) => setSelectedSlug(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                >
                  {pages.map((p) => (
                    <option key={p.id} value={p.slug}>
                      {p.title} (/status/{p.slug})
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Group Name</label>
                <input
                  type="text"
                  value={groupName}
                  onChange={(e) => setGroupName(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
            </div>

            <div>
              <label className="block text-xs text-slate-400 mb-2">
                Included Monitors
              </label>
              <div className="flex flex-wrap gap-2">
                {monitors.map((m) => {
                  const active = selectedMonitorIds.includes(m.id);
                  return (
                    <button
                      type="button"
                      key={m.id}
                      onClick={() =>
                        setSelectedMonitorIds((prev) =>
                          prev.includes(m.id)
                            ? prev.filter((x) => x !== m.id)
                            : [...prev, m.id]
                        )
                      }
                      className={`rounded-full px-3 py-1 text-xs font-medium border ${
                        active
                          ? 'border-emerald-500 bg-emerald-500/20 text-emerald-300'
                          : 'border-slate-700 bg-slate-950 text-slate-400'
                      }`}
                    >
                      {m.name}
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="flex items-center justify-between">
              <Link
                to={`/status/${selectedSlug}`}
                className="text-xs text-emerald-400 hover:underline"
              >
                Open /status/{selectedSlug} →
              </Link>
              <button
                type="submit"
                className="rounded-lg bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-emerald-400"
              >
                Save Status Page Monitors
              </button>
            </div>
          </form>

          {/* Post Incident */}
          <form onSubmit={handlePostIncident} className="space-y-3 border-t border-slate-800 pt-4">
            <h3 className="text-xs font-semibold uppercase text-slate-400">
              Post Incident Banner
            </h3>
            <input
              type="text"
              required
              value={incidentTitle}
              onChange={(e) => setIncidentTitle(e.target.value)}
              placeholder="Incident Title (e.g. Scheduled Maintenance)"
              className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <textarea
              required
              rows={2}
              value={incidentContent}
              onChange={(e) => setIncidentContent(e.target.value)}
              placeholder="Details..."
              className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <button
              type="submit"
              className="rounded-lg border border-amber-500/40 bg-amber-500/15 px-4 py-1.5 text-xs font-semibold text-amber-300 hover:bg-amber-500/25"
            >
              Pin Incident
            </button>
          </form>

          {/* Create new status page */}
          <form onSubmit={handleCreatePage} className="flex flex-wrap gap-2 border-t border-slate-800 pt-4">
            <input
              type="text"
              required
              value={newSlug}
              onChange={(e) => setNewSlug(e.target.value)}
              placeholder="slug (e.g. api)"
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            />
            <input
              type="text"
              required
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
              placeholder="Page Title"
              className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            />
            <button
              type="submit"
              className="flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-medium text-white hover:bg-slate-700"
            >
              <Plus className="h-3.5 w-3.5" /> New Page
            </button>
          </form>
        </section>

        {/* Security */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
          <div className="flex items-center gap-2 text-base font-semibold text-white">
            <KeyRound className="h-5 w-5 text-emerald-400" />
            Change Password
          </div>
          <form onSubmit={handleChangePassword} className="grid grid-cols-1 sm:grid-cols-3 gap-3">
            <input
              type="password"
              required
              value={currentPassword}
              onChange={(e) => setCurrentPassword(e.target.value)}
              placeholder="Current Password"
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <input
              type="password"
              required
              minLength={6}
              value={newPassword}
              onChange={(e) => setNewPassword(e.target.value)}
              placeholder="New Password"
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <button
              type="submit"
              className="rounded-lg bg-slate-800 px-4 py-2 text-sm font-medium text-white hover:bg-slate-700"
            >
              Update Password
            </button>
          </form>
        </section>

        {/* API Keys */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
          <div className="flex items-center gap-2 text-base font-semibold text-white">
            <Key className="h-5 w-5 text-emerald-400" />
            API Keys
          </div>
          {createdKey && (
            <div className="rounded-lg border border-emerald-500/40 bg-emerald-500/10 p-3 text-xs text-emerald-300 space-y-1">
              <div className="font-semibold">Copy your new API key now (shown only once):</div>
              <code className="block break-all bg-slate-950 p-2 rounded text-emerald-200">{createdKey}</code>
            </div>
          )}
          <form
            onSubmit={async (e) => {
              e.preventDefault();
              setErr('');
              setCreatedKey('');
              try {
                const res = await apiFetch<{ key: string }>('/api/api-keys', {
                  method: 'POST',
                  body: JSON.stringify({ name: apiKeyName }),
                });
                setCreatedKey(res.key);
                setApiKeyName('');
                load();
              } catch (e: any) {
                setErr(e.message);
              }
            }}
            className="flex gap-2"
          >
            <input
              type="text"
              required
              value={apiKeyName}
              onChange={(e) => setApiKeyName(e.target.value)}
              placeholder="Key name (e.g. CI/CD)"
              className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <button
              type="submit"
              className="rounded-lg bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-emerald-400"
            >
              Generate Key
            </button>
          </form>
          <div className="divide-y divide-slate-800">
            {apiKeys.map((k) => (
              <div key={k.id} className="py-2.5 flex items-center justify-between text-xs">
                <div>
                  <span className="font-medium text-white">{k.name}</span>
                  <span className="ml-2 text-slate-400">{k.key_prefix}•••</span>
                </div>
                <button
                  onClick={async () => {
                    await apiFetch(`/api/api-keys/${k.id}`, { method: 'DELETE' });
                    load();
                  }}
                  className="text-rose-400 hover:text-rose-300 p-1"
                  title="Revoke key"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            ))}
          </div>
        </section>

        {/* 2FA */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/60 p-6 space-y-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2 text-base font-semibold text-white">
              <KeyRound className="h-5 w-5 text-emerald-400" />
              Two-Factor Authentication (2FA)
            </div>
            <span
              className={`rounded-full px-2.5 py-0.5 text-xs font-bold ${
                twofaEnabled
                  ? 'bg-emerald-500/20 text-emerald-400'
                  : 'bg-slate-800 text-slate-400'
              }`}
            >
              {twofaEnabled ? 'Enabled' : 'Disabled'}
            </span>
          </div>

          {twofaEnabled ? (
            <button
              onClick={async () => {
                await apiFetch('/api/auth/2fa/disable', { method: 'POST' });
                setTwofaEnabled(false);
                setTotpSecret('');
                setTotpUri('');
                setMsg('2FA disabled');
              }}
              className="rounded-lg border border-rose-500/40 bg-rose-500/10 px-4 py-2 text-xs font-semibold text-rose-300 hover:bg-rose-500/20"
            >
              Disable 2FA
            </button>
          ) : (
            <div className="space-y-3">
              {!totpSecret ? (
                <button
                  onClick={async () => {
                    const res = await apiFetch<{ secret: string; otpauthUrl: string }>(
                      '/api/auth/2fa/setup',
                      { method: 'POST' }
                    );
                    setTotpSecret(res.secret);
                    setTotpUri(res.otpauthUrl);
                  }}
                  className="rounded-lg bg-slate-800 px-4 py-2 text-xs font-semibold text-white hover:bg-slate-700"
                >
                  Setup 2FA
                </button>
              ) : (
                <form
                  onSubmit={async (e) => {
                    e.preventDefault();
                    setErr('');
                    try {
                      await apiFetch('/api/auth/2fa/enable', {
                        method: 'POST',
                        body: JSON.stringify({ code: totpCode }),
                      });
                      setTwofaEnabled(true);
                      setTotpSecret('');
                      setTotpUri('');
                      setTotpCode('');
                      setMsg('2FA enabled successfully!');
                    } catch (e: any) {
                      setErr(e.message);
                    }
                  }}
                  className="space-y-3"
                >
                  <div className="rounded-lg bg-slate-950 border border-slate-800 p-3 text-xs space-y-1">
                    <div className="text-slate-400">Secret Key (add to Authenticator app):</div>
                    <code className="block text-emerald-300 font-mono break-all">{totpSecret}</code>
                    <div className="text-slate-500 truncate">URI: {totpUri}</div>
                  </div>
                  <div className="flex gap-2">
                    <input
                      type="text"
                      required
                      maxLength={6}
                      value={totpCode}
                      onChange={(e) => setTotpCode(e.target.value)}
                      placeholder="6-digit code"
                      className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                    />
                    <button
                      type="submit"
                      className="rounded-lg bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-emerald-400"
                    >
                      Verify & Enable
                    </button>
                  </div>
                </form>
              )}
            </div>
          )}
        </section>

        {/* Database */}
        <section className="rounded-2xl border border-slate-800 bg-slate-900/60 p-6 flex items-center justify-between">
          <div className="flex items-center gap-3">
            <Database className="h-5 w-5 text-emerald-400" />
            <div>
              <div className="text-sm font-semibold text-white">SQLite Maintenance</div>
              <div className="text-xs text-slate-400">
                Run VACUUM to reclaim unused space in beacon.db
              </div>
            </div>
          </div>
          <button
            onClick={handleShrinkDb}
            className="rounded-lg border border-slate-700 bg-slate-950 px-4 py-2 text-xs font-medium text-slate-200 hover:bg-slate-800"
          >
            Shrink Database
          </button>
        </section>
      </div>
    </div>
  );
};
