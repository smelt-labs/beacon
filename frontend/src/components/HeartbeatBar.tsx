import React from 'react';
import { Heartbeat } from '../types';

interface Props {
  heartbeats: Heartbeat[];
  maxBeats?: number;
  height?: string;
}

export const HeartbeatBar: React.FC<Props> = ({
  heartbeats,
  maxBeats = 40,
  height = 'h-7',
}) => {
  const slice = heartbeats.slice(-maxBeats);
  const emptyCount = Math.max(0, maxBeats - slice.length);

  return (
    <div className="flex items-center gap-[3px]" aria-label="Heartbeat history">
      {Array.from({ length: emptyCount }).map((_, idx) => (
        <div
          key={`empty-${idx}`}
          className={`w-1.5 ${height} rounded-full bg-slate-800/70`}
          title="No data"
        />
      ))}
      {slice.map((hb) => {
        let color = 'bg-emerald-500 hover:bg-emerald-400';
        let label = 'UP';
        if (hb.status === 0) {
          color = 'bg-rose-500 hover:bg-rose-400';
          label = 'DOWN';
        } else if (hb.status === 2) {
          color = 'bg-amber-400 hover:bg-amber-300';
          label = 'PENDING';
        } else if (hb.status === 3) {
          color = 'bg-sky-400 hover:bg-sky-300';
          label = 'MAINTENANCE';
        }

        const pingText = hb.ping !== null ? `${hb.ping}ms` : 'N/A';
        return (
          <div
            key={hb.id}
            className={`w-1.5 ${height} rounded-full transition-transform hover:scale-y-110 cursor-pointer ${color}`}
            title={`${hb.time} | ${label} | ${pingText} | ${hb.msg}`}
          />
        );
      })}
    </div>
  );
};
