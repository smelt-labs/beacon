import React, { useState } from 'react';
import { Activity } from 'lucide-react';
import { apiFetch, setToken } from '../api';

interface Props {
  needSetup: boolean;
  onAuthenticated: () => void;
}

export const AuthPage: React.FC<Props> = ({ needSetup, onAuthenticated }) => {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [requires2fa, setRequires2fa] = useState(false);
  const [totpCode, setTotpCode] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');

    if (needSetup && password !== confirmPassword) {
      setError('Passwords do not match');
      return;
    }

    setLoading(true);
    try {
      const endpoint = needSetup ? '/api/auth/setup' : '/api/auth/login';
      const data = await apiFetch<{ token?: string; requires2fa?: boolean }>(endpoint, {
        method: 'POST',
        body: JSON.stringify({
          username,
          password,
          totp_code: requires2fa ? totpCode : undefined,
        }),
      });
      if (data.requires2fa) {
        setRequires2fa(true);
        setLoading(false);
        return;
      }
      if (data.token) {
        setToken(data.token);
        onAuthenticated();
      }
    } catch (err: any) {
      setError(err.message || 'Authentication failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center bg-slate-950 p-4">
      <div className="w-full max-w-md rounded-2xl border border-slate-800 bg-slate-900/90 p-8 shadow-2xl">
        <div className="flex flex-col items-center mb-6">
          <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400 mb-3">
            <Activity className="h-7 w-7" />
          </div>
          <h1 className="text-2xl font-bold text-white">Beacon</h1>
          <p className="text-sm text-slate-400 mt-1">
            {needSetup
              ? 'Create your admin account'
              : requires2fa
              ? 'Enter your 6-digit 2FA code'
              : 'Sign in to your dashboard'}
          </p>
        </div>

        {error && (
          <div className="mb-4 rounded-lg border border-rose-500/40 bg-rose-500/10 px-4 py-2.5 text-sm text-rose-300">
            {error}
          </div>
        )}

        <form onSubmit={handleSubmit} className="space-y-4">
          {!requires2fa ? (
            <>
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Username
                </label>
                <input
                  type="text"
                  required
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white focus:border-emerald-500 focus:outline-none"
                  placeholder="admin"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-400 mb-1">
                  Password
                </label>
                <input
                  type="password"
                  required
                  minLength={6}
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white focus:border-emerald-500 focus:outline-none"
                  placeholder="••••••••"
                />
              </div>
              {needSetup && (
                <div>
                  <label className="block text-xs font-medium text-slate-400 mb-1">
                    Confirm Password
                  </label>
                  <input
                    type="password"
                    required
                    minLength={6}
                    value={confirmPassword}
                    onChange={(e) => setConfirmPassword(e.target.value)}
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white focus:border-emerald-500 focus:outline-none"
                    placeholder="••••••••"
                  />
                </div>
              )}
            </>
          ) : (
            <div>
              <label className="block text-xs font-medium text-slate-400 mb-1">
                Authenticator Code
              </label>
              <input
                type="text"
                required
                autoFocus
                maxLength={6}
                value={totpCode}
                onChange={(e) => setTotpCode(e.target.value)}
                className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-center tracking-widest text-lg text-white focus:border-emerald-500 focus:outline-none"
                placeholder="000000"
              />
            </div>
          )}

          <button
            type="submit"
            disabled={loading}
            className="w-full rounded-lg bg-emerald-500 py-2.5 text-sm font-semibold text-slate-950 hover:bg-emerald-400 disabled:opacity-50 transition-colors"
          >
            {loading
              ? 'Please wait...'
              : needSetup
              ? 'Create Admin Account'
              : requires2fa
              ? 'Verify 2FA'
              : 'Sign In'}
          </button>
        </form>
      </div>
    </div>
  );
};
