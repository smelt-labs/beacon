import React, { useState } from 'react';
import { Bell, Send, Trash2, X } from 'lucide-react';
import { NotificationItem } from '../types';
import { apiFetch } from '../api';

interface Props {
  notifications: NotificationItem[];
  onClose: () => void;
  onRefresh: () => void;
}

export const NotificationsModal: React.FC<Props> = ({
  notifications,
  onClose,
  onRefresh,
}) => {
  const [name, setName] = useState('');
  const [type, setType] = useState('webhook');
  const [webhookURL, setWebhookURL] = useState('');
  const [discordWebhookUrl, setDiscordWebhookUrl] = useState('');
  const [telegramBotToken, setTelegramBotToken] = useState('');
  const [telegramChatID, setTelegramChatID] = useState('');
  const [slackwebhookURL, setSlackwebhookURL] = useState('');
  const [ntfyTopic, setNtfyTopic] = useState('');
  const [ntfyServer, setNtfyServer] = useState('https://ntfy.sh');
  const [pushoverUser, setPushoverUser] = useState('');
  const [pushoverToken, setPushoverToken] = useState('');
  const [pagerdutyKey, setPagerdutyKey] = useState('');
  const [opsgenieKey, setOpsgenieKey] = useState('');
  const [opsgenieRegion, setOpsgenieRegion] = useState('us');
  const [teamsUrl, setTeamsUrl] = useState('');
  const [matrixHomeserver, setMatrixHomeserver] = useState('https://matrix.org');
  const [matrixRoomId, setMatrixRoomId] = useState('');
  const [matrixToken, setMatrixToken] = useState('');
  const [smtpHost, setSmtpHost] = useState('');
  const [smtpPort, setSmtpPort] = useState('587');
  const [smtpFrom, setSmtpFrom] = useState('');
  const [smtpTo, setSmtpTo] = useState('');
  const [smtpUsername, setSmtpUsername] = useState('');
  const [smtpPassword, setSmtpPassword] = useState('');
  const [customMessage, setCustomMessage] = useState('');
  const [statusMsg, setStatusMsg] = useState('');
  const [error, setError] = useState('');

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setStatusMsg('');

    let config: Record<string, any> = {};
    if (type === 'webhook') config = { webhookURL };
    else if (type === 'discord') config = { discordWebhookUrl };
    else if (type === 'telegram') config = { telegramBotToken, telegramChatID };
    else if (type === 'slack' || type === 'mattermost') config = { slackwebhookURL };
    else if (type === 'ntfy') config = { ntfyserverurl: ntfyServer, ntfytopic: ntfyTopic };
    else if (type === 'pushover') config = { pushoveruserkey: pushoverUser, pushoverapptoken: pushoverToken };
    else if (type === 'pagerduty') config = { pagerdutyIntegrationKey: pagerdutyKey };
    else if (type === 'opsgenie') config = { opsgenieApiKey: opsgenieKey, opsgenieRegion };
    else if (type === 'teams') config = { webhookUrl: teamsUrl };
    else if (type === 'matrix') config = { homeserverUrl: matrixHomeserver, internalRoomId: matrixRoomId, accessToken: matrixToken };
    else if (type === 'smtp') {
      config = {
        smtpHost,
        smtpPort: parseInt(smtpPort, 10) || 587,
        smtpFrom,
        smtpTo,
        smtpUsername,
        smtpPassword,
      };
    }

    if (customMessage.trim()) {
      config.customMessage = customMessage.trim();
    }

    try {
      await apiFetch('/api/notifications', {
        method: 'POST',
        body: JSON.stringify({ name, type, config }),
      });
      setName('');
      setCustomMessage('');
      setStatusMsg('Notification provider added.');
      onRefresh();
    } catch (err: any) {
      setError(err.message);
    }
  };

  const handleTest = async (id: number) => {
    setError('');
    setStatusMsg('');
    try {
      await apiFetch(`/api/notifications/${id}/test`, { method: 'POST' });
      setStatusMsg('Test notification sent!');
    } catch (err: any) {
      setError(err.message);
    }
  };

  const handleDelete = async (id: number) => {
    await apiFetch(`/api/notifications/${id}`, { method: 'DELETE' });
    onRefresh();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
      <div className="w-full max-w-2xl max-h-[90vh] overflow-y-auto rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
        <div className="flex items-center justify-between mb-5">
          <div className="flex items-center gap-2">
            <Bell className="h-5 w-5 text-emerald-400" />
            <h2 className="text-xl font-semibold text-white">Notifications</h2>
          </div>
          <button
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-800 hover:text-white"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {error && (
          <div className="mb-4 rounded-lg border border-rose-500/40 bg-rose-500/10 px-4 py-2 text-sm text-rose-300">
            {error}
          </div>
        )}
        {statusMsg && (
          <div className="mb-4 rounded-lg border border-emerald-500/40 bg-emerald-500/10 px-4 py-2 text-sm text-emerald-300">
            {statusMsg}
          </div>
        )}

        <div className="space-y-2 mb-6">
          {notifications.length === 0 ? (
            <p className="text-sm text-slate-400">No notification providers configured yet.</p>
          ) : (
            notifications.map((n) => (
              <div
                key={n.id}
                className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950 px-4 py-3"
              >
                <div>
                  <div className="font-medium text-white text-sm">{n.name}</div>
                  <div className="text-xs text-slate-400 uppercase">{n.type}</div>
                </div>
                <div className="flex items-center gap-2">
                  <button
                    onClick={() => handleTest(n.id)}
                    className="flex items-center gap-1 rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-800"
                  >
                    <Send className="h-3.5 w-3.5" /> Test
                  </button>
                  <button
                    onClick={() => handleDelete(n.id)}
                    className="rounded-lg p-1.5 text-rose-400 hover:bg-rose-500/10"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>

        <form onSubmit={handleCreate} className="space-y-4 border-t border-slate-800 pt-5">
          <h3 className="text-sm font-semibold text-slate-200">Add Notification Provider</h3>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label className="block text-xs text-slate-400 mb-1">Provider Type</label>
              <select
                value={type}
                onChange={(e) => setType(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              >
                <option value="webhook">Webhook (JSON)</option>
                <option value="discord">Discord</option>
                <option value="telegram">Telegram</option>
                <option value="slack">Slack</option>
                <option value="mattermost">Mattermost</option>
                <option value="teams">Microsoft Teams</option>
                <option value="smtp">Email (SMTP)</option>
                <option value="ntfy">ntfy</option>
                <option value="pushover">Pushover</option>
                <option value="pagerduty">PagerDuty</option>
                <option value="opsgenie">Opsgenie</option>
                <option value="matrix">Matrix</option>
              </select>
            </div>
            <div>
              <label className="block text-xs text-slate-400 mb-1">Friendly Name</label>
              <input
                type="text"
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ops Channel"
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          </div>

          {type === 'webhook' && (
            <div>
              <label className="block text-xs text-slate-400 mb-1">Webhook URL</label>
              <input
                type="url"
                required
                value={webhookURL}
                onChange={(e) => setWebhookURL(e.target.value)}
                placeholder="https://hooks.example.com/..."
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          )}

          {type === 'discord' && (
            <div>
              <label className="block text-xs text-slate-400 mb-1">Discord Webhook URL</label>
              <input
                type="url"
                required
                value={discordWebhookUrl}
                onChange={(e) => setDiscordWebhookUrl(e.target.value)}
                placeholder="https://discord.com/api/webhooks/..."
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          )}

          {type === 'telegram' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs text-slate-400 mb-1">Bot Token</label>
                <input
                  type="text"
                  required
                  value={telegramBotToken}
                  onChange={(e) => setTelegramBotToken(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Chat ID</label>
                <input
                  type="text"
                  required
                  value={telegramChatID}
                  onChange={(e) => setTelegramChatID(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
            </div>
          )}

          {(type === 'slack' || type === 'mattermost') && (
            <div>
              <label className="block text-xs text-slate-400 mb-1">Webhook URL</label>
              <input
                type="url"
                required
                value={slackwebhookURL}
                onChange={(e) => setSlackwebhookURL(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          )}

          {type === 'teams' && (
            <div>
              <label className="block text-xs text-slate-400 mb-1">Microsoft Teams Webhook URL</label>
              <input
                type="url"
                required
                value={teamsUrl}
                onChange={(e) => setTeamsUrl(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          )}

          {type === 'ntfy' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs text-slate-400 mb-1">Server URL</label>
                <input
                  type="url"
                  required
                  value={ntfyServer}
                  onChange={(e) => setNtfyServer(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Topic</label>
                <input
                  type="text"
                  required
                  value={ntfyTopic}
                  onChange={(e) => setNtfyTopic(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
            </div>
          )}

          {type === 'pushover' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs text-slate-400 mb-1">User Key</label>
                <input
                  type="text"
                  required
                  value={pushoverUser}
                  onChange={(e) => setPushoverUser(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">App Token</label>
                <input
                  type="text"
                  required
                  value={pushoverToken}
                  onChange={(e) => setPushoverToken(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
            </div>
          )}

          {type === 'pagerduty' && (
            <div>
              <label className="block text-xs text-slate-400 mb-1">Integration Key (Events v2)</label>
              <input
                type="text"
                required
                value={pagerdutyKey}
                onChange={(e) => setPagerdutyKey(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
              />
            </div>
          )}

          {type === 'opsgenie' && (
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <div className="sm:col-span-2">
                <label className="block text-xs text-slate-400 mb-1">API Key</label>
                <input
                  type="text"
                  required
                  value={opsgenieKey}
                  onChange={(e) => setOpsgenieKey(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Region</label>
                <select
                  value={opsgenieRegion}
                  onChange={(e) => setOpsgenieRegion(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                >
                  <option value="us">US</option>
                  <option value="eu">EU</option>
                </select>
              </div>
            </div>
          )}

          {type === 'matrix' && (
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <div>
                <label className="block text-xs text-slate-400 mb-1">Homeserver URL</label>
                <input
                  type="url"
                  required
                  value={matrixHomeserver}
                  onChange={(e) => setMatrixHomeserver(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Room ID</label>
                <input
                  type="text"
                  required
                  value={matrixRoomId}
                  onChange={(e) => setMatrixRoomId(e.target.value)}
                  placeholder="!room:matrix.org"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Access Token</label>
                <input
                  type="password"
                  required
                  value={matrixToken}
                  onChange={(e) => setMatrixToken(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
            </div>
          )}

          {type === 'smtp' && (
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs text-slate-400 mb-1">SMTP Host</label>
                <input
                  type="text"
                  required
                  value={smtpHost}
                  onChange={(e) => setSmtpHost(e.target.value)}
                  placeholder="smtp.gmail.com"
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Port</label>
                <input
                  type="number"
                  required
                  value={smtpPort}
                  onChange={(e) => setSmtpPort(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">From Email</label>
                <input
                  type="email"
                  required
                  value={smtpFrom}
                  onChange={(e) => setSmtpFrom(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">To Email</label>
                <input
                  type="email"
                  required
                  value={smtpTo}
                  onChange={(e) => setSmtpTo(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Username</label>
                <input
                  type="text"
                  value={smtpUsername}
                  onChange={(e) => setSmtpUsername(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-400 mb-1">Password</label>
                <input
                  type="password"
                  value={smtpPassword}
                  onChange={(e) => setSmtpPassword(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                />
              </div>
            </div>
          )}

          <div>
            <label className="block text-xs text-slate-400 mb-1">
              Custom Message Template (optional — supports {'{{name}}'}, {'{{status}}'}, {'{{msg}}'}, {'{{ping}}'}, {'{{url}}'})
            </label>
            <input
              type="text"
              value={customMessage}
              onChange={(e) => setCustomMessage(e.target.value)}
              placeholder="[{{status}}] {{name}} ({{ping}}): {{msg}}"
              className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
          </div>

          <div className="flex justify-end">
            <button
              type="submit"
              className="rounded-lg bg-emerald-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-emerald-400"
            >
              Add Provider
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};
