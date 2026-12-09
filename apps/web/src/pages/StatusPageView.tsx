import React, { useEffect, useState } from 'react';
import { useParams, Link } from 'react-router-dom';
import { Activity, AlertTriangle, CheckCircle2, XCircle } from 'lucide-react';
import { apiFetch } from '../api';
import { Heartbeat, IncidentItem, StatusPageConfig } from '../types';
import { HeartbeatBar } from '../components/HeartbeatBar';

interface StatusMonitor {
  id: number;
  name: string;
  type: string;
  uptime_24h: number;
  heartbeats: Heartbeat[];
}

interface StatusGroup {
  id: number;
  name: string;
  monitors: StatusMonitor[];
}

export const StatusPageView: React.FC = () => {
  const { slug = 'default' } = useParams<{ slug: string }>();
  const [config, setConfig] = useState<StatusPageConfig | null>(null);
  const [groups, setGroups] = useState<StatusGroup[]>([]);
  const [incidents, setIncidents] = useState<IncidentItem[]>([]);
  const [error, setError] = useState('');

  useEffect(() => {
    const load = async () => {
      try {
        const res = await apiFetch<{
          config: StatusPageConfig;
          groups: StatusGroup[];
          incidents: IncidentItem[];
        }>(`/api/status-pages/${slug}`);
        setConfig(res.config);
        setGroups(res.groups);
        setIncidents(res.incidents);
      } catch (err: any) {
        setError(err.message || 'Status page not found');
      }
    };
    load();
    const timer = setInterval(load, 30000);
    return () => clearInterval(timer);
  }, [slug]);

  if (error) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-slate-950 text-slate-300">
        <div className="text-center">
          <p className="text-lg font-semibold text-rose-400 mb-2">{error}</p>
          <Link to="/" className="text-sm text-emerald-400 hover:underline">
            Back to Dashboard
          </Link>
        </div>
      </div>
    );
  }

  if (!config) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-slate-950 text-slate-400">
        Loading status page...
      </div>
    );
  }

  const allMonitors = groups.flatMap((g) => g.monitors);
  const downCount = allMonitors.filter((m) => {
    const last = m.heartbeats[m.heartbeats.length - 1];
    return last && last.status === 0;
  }).length;

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 py-10 px-4">
      <div className="max-w-3xl mx-auto space-y-6">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400">
              <Activity className="h-6 w-6" />
            </div>
            <div>
              <h1 className="text-2xl font-bold text-white">{config.title}</h1>
              {config.description && (
                <p className="text-sm text-slate-400">{config.description}</p>
              )}
            </div>
          </div>
          <Link
            to="/"
            className="text-xs text-slate-400 hover:text-emerald-400 border border-slate-800 rounded-lg px-3 py-1.5"
          >
            Dashboard
          </Link>
        </div>

        {/* Overall Banner */}
        <div
          className={`rounded-2xl border p-5 flex items-center gap-3 ${
            downCount === 0
              ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300'
              : 'border-rose-500/30 bg-rose-500/10 text-rose-300'
          }`}
        >
          {downCount === 0 ? (
            <>
              <CheckCircle2 className="h-6 w-6 shrink-0" />
              <span className="font-semibold text-lg">All Systems Operational</span>
            </>
          ) : (
            <>
              <XCircle className="h-6 w-6 shrink-0" />
              <span className="font-semibold text-lg">
                {downCount} {downCount === 1 ? 'System' : 'Systems'} Experiencing Issues
              </span>
            </>
          )}
        </div>

        {/* Active Incidents */}
        {incidents.map((inc) => (
          <div
            key={inc.id}
            className="rounded-2xl border border-amber-500/40 bg-amber-500/10 p-5 space-y-1.5"
          >
            <div className="flex items-center gap-2 text-amber-300 font-semibold">
              <AlertTriangle className="h-5 w-5" />
              <span>{inc.title}</span>
            </div>
            <p className="text-sm text-slate-200 whitespace-pre-wrap">{inc.content}</p>
            <p className="text-xs text-slate-400">{inc.created_at}</p>
          </div>
        ))}

        {/* Groups */}
        {groups.length === 0 ? (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/50 p-8 text-center text-slate-400 text-sm">
            No monitor groups configured for this status page yet.
          </div>
        ) : (
          groups.map((g) => (
            <div
              key={g.id}
              className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5 space-y-4"
            >
              <h2 className="text-base font-semibold text-white">{g.name}</h2>
              <div className="divide-y divide-slate-800/80">
                {g.monitors.map((m) => {
                  const last = m.heartbeats[m.heartbeats.length - 1];
                  const isUp = !last || last.status === 1;
                  return (
                    <div key={m.id} className="py-3.5 first:pt-0 last:pb-0 space-y-2">
                      <div className="flex items-center justify-between">
                        <div className="flex items-center gap-2.5">
                          <span
                            className={`inline-block h-2.5 w-2.5 rounded-full ${
                              isUp ? 'bg-emerald-400' : 'bg-rose-500'
                            }`}
                          />
                          <span className="font-medium text-sm text-slate-100">{m.name}</span>
                        </div>
                        <span className="text-xs font-medium text-slate-400">
                          {m.uptime_24h.toFixed(2)}% (24h)
                        </span>
                      </div>
                      <HeartbeatBar heartbeats={m.heartbeats} maxBeats={30} height="h-6" />
                    </div>
                  );
                })}
              </div>
            </div>
          ))
        )}

        {config.show_powered_by !== 0 && (
          <p className="text-center text-xs text-slate-500 pt-4">
            Powered by Beacon
          </p>
        )}
      </div>
    </div>
  );
};
