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
    else if (type === 'slack') config = { slackwebhookURL };
    else if (type === 'ntfy') config = { ntfyserverurl: ntfyServer, ntfytopic: ntfyTopic };

    try {
      await apiFetch('/api/notifications', {
        method: 'POST',
        body: JSON.stringify({ name, type, config }),
      });
      setName('');
      setWebhookURL('');
      setDiscordWebhookUrl('');
      setTelegramBotToken('');
      setTelegramChatID('');
      setSlackwebhookURL('');
      setNtfyTopic('');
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
                <option value="ntfy">ntfy</option>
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

          {type === 'slack' && (
            <div>
              <label className="block text-xs text-slate-400 mb-1">Slack Webhook URL</label>
              <input
                type="url"
                required
                value={slackwebhookURL}
                onChange={(e) => setSlackwebhookURL(e.target.value)}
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
