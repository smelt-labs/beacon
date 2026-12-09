import React, { useState } from 'react';
import { X } from 'lucide-react';
import { MonitorView, NotificationItem } from '../types';
import { apiFetch } from '../api';

interface Props {
  monitor?: MonitorView | null;
  notifications: NotificationItem[];
  onClose: () => void;
  onSaved: () => void;
}

const MONITOR_TYPES = [
  { value: 'http', label: 'HTTP(s)' },
  { value: 'keyword', label: 'HTTP(s) - Keyword' },
  { value: 'json-query', label: 'HTTP(s) - JSON Query' },
  { value: 'websocket', label: 'WebSocket (ws/wss)' },
  { value: 'port', label: 'TCP Port' },
  { value: 'ping', label: 'Ping' },
  { value: 'dns', label: 'DNS' },
  { value: 'redis', label: 'Redis' },
  { value: 'smtp', label: 'SMTP' },
  { value: 'docker', label: 'Docker Container' },
  { value: 'push', label: 'Push' },
];

export const MonitorFormModal: React.FC<Props> = ({
  monitor,
  notifications,
  onClose,
  onSaved,
}) => {
  const isEdit = Boolean(monitor);
  const parsedExtra = (() => {
    try {
      return monitor?.extra_config ? JSON.parse(monitor.extra_config) : {};
    } catch {
      return {};
    }
  })();

  const [name, setName] = useState(monitor?.name ?? '');
  const [type, setType] = useState(monitor?.type ?? 'http');
  const [url, setUrl] = useState(monitor?.url ?? 'https://');
  const [method, setMethod] = useState(monitor?.method ?? 'GET');
  const [hostname, setHostname] = useState(monitor?.hostname ?? '');
  const [port, setPort] = useState(monitor?.port?.toString() ?? '80');
  const [dnsType, setDnsType] = useState(monitor?.dns_resolve_type ?? 'A');
  const [dnsServer, setDnsServer] = useState(monitor?.dns_resolve_server ?? '1.1.1.1');
  const [keyword, setKeyword] = useState(monitor?.keyword ?? '');
  const [invertKeyword, setInvertKeyword] = useState(Boolean(monitor?.invert_keyword));
  const [jsonPath, setJsonPath] = useState(monitor?.json_path ?? '');
  const [expectedValue, setExpectedValue] = useState(monitor?.expected_value ?? '');
  const [dockerContainer, setDockerContainer] = useState(parsedExtra.docker_container ?? '');
  const [dockerSocket, setDockerSocket] = useState(parsedExtra.docker_socket ?? '/var/run/docker.sock');
  const [redisPassword, setRedisPassword] = useState(parsedExtra.redis_password ?? '');
  const [intervalSecs, setIntervalSecs] = useState(monitor?.interval_secs?.toString() ?? '60');
  const [maxRetries, setMaxRetries] = useState(monitor?.max_retries?.toString() ?? '0');
  const [timeoutSecs, setTimeoutSecs] = useState(monitor?.timeout_secs?.toString() ?? '48');
  const [ignoreTls, setIgnoreTls] = useState(Boolean(monitor?.ignore_tls));
  const [upsideDown, setUpsideDown] = useState(Boolean(monitor?.upside_down));
  const [selectedNotifs, setSelectedNotifs] = useState<number[]>(monitor?.notification_ids ?? []);
  const [error, setError] = useState('');
  const [saving, setSaving] = useState(false);

  const toggleNotif = (id: number) => {
    setSelectedNotifs((prev) =>
      prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]
    );
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setSaving(true);
    try {
      const extra_config: Record<string, any> = {};
      if (type === 'docker') {
        extra_config.docker_container = dockerContainer;
        extra_config.docker_socket = dockerSocket;
      }
      if (type === 'redis' && redisPassword) {
        extra_config.redis_password = redisPassword;
      }

      const payload = {
        name,
        type,
        url: ['http', 'keyword', 'json-query', 'websocket'].includes(type) ? url : null,
        method,
        hostname: ['port', 'tcp', 'ping', 'dns', 'redis', 'smtp'].includes(type) ? hostname : null,
        port: ['port', 'redis', 'smtp'].includes(type)
          ? parseInt(port, 10) || (type === 'redis' ? 6379 : type === 'smtp' ? 25 : 80)
          : null,
        dns_resolve_type: type === 'dns' ? dnsType : null,
        dns_resolve_server: type === 'dns' ? dnsServer : null,
        keyword: type === 'keyword' ? keyword : null,
        invert_keyword: invertKeyword,
        json_path: type === 'json-query' ? jsonPath : null,
        expected_value: type === 'json-query' ? expectedValue : null,
        interval_secs: parseInt(intervalSecs, 10) || 60,
        max_retries: parseInt(maxRetries, 10) || 0,
        timeout_secs: parseInt(timeoutSecs, 10) || 48,
        ignore_tls: ignoreTls,
        upside_down: upsideDown,
        extra_config,
        notification_ids: selectedNotifs,
      };

      if (isEdit && monitor) {
        await apiFetch(`/api/monitors/${monitor.id}`, {
          method: 'PUT',
          body: JSON.stringify(payload),
        });
      } else {
        await apiFetch('/api/monitors', {
          method: 'POST',
          body: JSON.stringify(payload),
        });
      }
      onSaved();
      onClose();
    } catch (err: any) {
      setError(err.message || 'Failed to save monitor');
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
      <div className="w-full max-w-xl max-h-[90vh] overflow-y-auto rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <div className="flex items-center justify-between mb-5">
          <h2 className="text-xl font-semibold text-white">
            {isEdit ? 'Edit Monitor' : 'Add New Monitor'}
          </h2>
          <button
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-800 hover:text-white"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {error && (
          <div className="mb-4 rounded-lg border border-rose-500/40 bg-rose-500/10 px-4 py-2.5 text-sm text-rose-300">
            {error}
          </div>
        )}

        <form onSubmit={handleSubmit} className="space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                Monitor Type
              </label>
              <select
                value={type}
                onChange={(e) => setType(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
              >
                {MONITOR_TYPES.map((t) => (
                  <option key={t.value} value={t.value}>
                    {t.label}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                Friendly Name
              </label>
              <input
                type="text"
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="My API Service"
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
              />
            </div>
          </div>

          {['http', 'keyword', 'json-query'].includes(type) && (
            <div className="grid grid-cols-1 sm:grid-cols-4 gap-3">
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Method
                </label>
                <select
                  value={method}
                  onChange={(e) => setMethod(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                >
                  {['GET', 'POST', 'HEAD', 'PUT', 'DELETE', 'OPTIONS'].map((m) => (
                    <option key={m} value={m}>{m}</option>
                  ))}
                </select>
              </div>
              <div className="sm:col-span-3">
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  URL
                </label>
                <input
                  type="url"
                  required
                  value={url}
                  onChange={(e) => setUrl(e.target.value)}
                  placeholder="https://example.com/health"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
            </div>
          )}

          {type === 'keyword' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Keyword
                </label>
                <input
                  type="text"
                  required
                  value={keyword}
                  onChange={(e) => setKeyword(e.target.value)}
                  placeholder="ok"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
              <div className="flex items-end pb-2">
                <label className="flex items-center gap-2 text-sm text-slate-300 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={invertKeyword}
                    onChange={(e) => setInvertKeyword(e.target.checked)}
                    className="rounded border-slate-600 bg-slate-950 text-emerald-500"
                  />
                  Invert Keyword (Alert if found)
                </label>
              </div>
            </div>
          )}

          {type === 'json-query' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  JSON Path (e.g. status or data.healthy)
                </label>
                <input
                  type="text"
                  required
                  value={jsonPath}
                  onChange={(e) => setJsonPath(e.target.value)}
                  placeholder="status"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Expected Value
                </label>
                <input
                  type="text"
                  required
                  value={expectedValue}
                  onChange={(e) => setExpectedValue(e.target.value)}
                  placeholder="ok"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
            </div>
          )}

          {type === 'websocket' && (
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                WebSocket URL (ws:// or wss://)
              </label>
              <input
                type="text"
                required
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder="wss://echo.websocket.org"
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
              />
            </div>
          )}

          {type === 'docker' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Container Name / ID
                </label>
                <input
                  type="text"
                  required
                  value={dockerContainer}
                  onChange={(e) => setDockerContainer(e.target.value)}
                  placeholder="beacon"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Docker Socket Path
                </label>
                <input
                  type="text"
                  value={dockerSocket}
                  onChange={(e) => setDockerSocket(e.target.value)}
                  placeholder="/var/run/docker.sock"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
            </div>
          )}

          {['port', 'ping', 'dns', 'redis', 'smtp'].includes(type) && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Hostname / IP
                </label>
                <input
                  type="text"
                  required
                  value={hostname}
                  onChange={(e) => setHostname(e.target.value)}
                  placeholder="example.com"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                />
              </div>
              {['port', 'redis', 'smtp'].includes(type) && (
                <div>
                  <label className="block text-xs font-medium text-slate-400 mb-1">
                    Port
                  </label>
                  <input
                    type="number"
                    required
                    value={port}
                    onChange={(e) => setPort(e.target.value)}
                    placeholder={type === 'redis' ? '6379' : type === 'smtp' ? '25' : '80'}
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                  />
                </div>
              )}
              {type === 'redis' && (
                <div className="sm:col-span-2">
                  <label className="block text-xs font-medium text-slate-400 mb-1">
                    Redis Password (optional)
                  </label>
                  <input
                    type="password"
                    value={redisPassword}
                    onChange={(e) => setRedisPassword(e.target.value)}
                    placeholder="••••••••"
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-emerald-500 focus:outline-none"
                  />
                </div>
              )}
              {type === 'dns' && (
                <div className="grid grid-cols-2 gap-2">
                  <div>
                    <label className="block text-xs font-medium text-slate-400 mb-1">
                      Record
                    </label>
                    <select
                      value={dnsType}
                      onChange={(e) => setDnsType(e.target.value)}
                      className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                    >
                      {['A', 'AAAA', 'CNAME', 'MX', 'TXT', 'NS'].map((r) => (
                        <option key={r} value={r}>{r}</option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-400 mb-1">
                      Resolver
                    </label>
                    <input
                      type="text"
                      value={dnsServer}
                      onChange={(e) => setDnsServer(e.target.value)}
                      className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                    />
                  </div>
                </div>
              )}
            </div>
          )}

          <div className="grid grid-cols-3 gap-3">
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                Interval (sec)
              </label>
              <input
                type="number"
                min={5}
                value={intervalSecs}
                onChange={(e) => setIntervalSecs(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                Retries
              </label>
              <input
                type="number"
                min={0}
                value={maxRetries}
                onChange={(e) => setMaxRetries(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                Timeout (sec)
              </label>
              <input
                type="number"
                min={1}
                value={timeoutSecs}
                onChange={(e) => setTimeoutSecs(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          </div>

          <div className="flex flex-wrap gap-5 pt-1">
            {['http', 'keyword', 'json-query'].includes(type) && (
              <label className="flex items-center gap-2 text-sm text-slate-300 cursor-pointer">
                <input
                  type="checkbox"
                  checked={ignoreTls}
                  onChange={(e) => setIgnoreTls(e.target.checked)}
                  className="rounded border-slate-600 bg-slate-950 text-emerald-500"
                />
                Ignore TLS/SSL errors
              </label>
            )}
            <label className="flex items-center gap-2 text-sm text-slate-300 cursor-pointer">
              <input
                type="checkbox"
                checked={upsideDown}
                onChange={(e) => setUpsideDown(e.target.checked)}
                className="rounded border-slate-600 bg-slate-950 text-emerald-500"
              />
              Upside Down Mode
            </label>
          </div>

          {notifications.length > 0 && (
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-2">
                Notifications
              </label>
              <div className="flex flex-wrap gap-2">
                {notifications.map((n) => {
                  const active = selectedNotifs.includes(n.id);
                  return (
                    <button
                      type="button"
                      key={n.id}
                      onClick={() => toggleNotif(n.id)}
                      className={`rounded-full px-3 py-1 text-xs font-medium border transition-colors ${
                        active
                          ? 'border-emerald-500 bg-emerald-500/20 text-emerald-300'
                          : 'border-slate-700 bg-slate-950 text-slate-400 hover:border-slate-600'
                      }`}
                    >
                      {n.name} ({n.type})
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          <div className="flex justify-end gap-3 pt-4 border-t border-slate-800">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg border border-slate-700 px-4 py-2 text-sm font-medium text-slate-300 hover:bg-slate-800"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={saving}
              className="rounded-lg bg-emerald-500 px-5 py-2 text-sm font-semibold text-slate-950 hover:bg-emerald-400 disabled:opacity-50"
            >
              {saving ? 'Saving...' : isEdit ? 'Save Changes' : 'Create Monitor'}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};
