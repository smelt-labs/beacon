export interface Heartbeat {
  id: number;
  monitor_id: number;
  status: number; // 0 = DOWN, 1 = UP, 2 = PENDING, 3 = MAINTENANCE
  time: string;
  msg: string;
  ping: number | null;
  important: number;
  duration: number;
  retries: number;
}

export interface MonitorTagView {
  tag_id: number;
  name: string;
  color: string;
  value?: string | null;
}

export interface TlsInfoView {
  valid: number;
  subject?: string | null;
  issuer?: string | null;
  valid_from?: string | null;
  valid_to?: string | null;
  days_remaining?: number | null;
  updated_at: string;
}

export interface ApiKeyItem {
  id: number;
  name: string;
  key_prefix: string;
  active: number;
  expires_at?: string | null;
  created_at: string;
}

export interface MonitorView {
  id: number;
  user_id: number;
  name: string;
  description?: string | null;
  type: string;
  active: number;
  interval_secs: number;
  retry_interval_secs: number;
  resend_interval: number;
  max_retries: number;
  timeout_secs: number;
  upside_down: number;
  url?: string | null;
  method: string;
  headers?: string | null;
  body?: string | null;
  accepted_status_codes: string;
  max_redirects: number;
  ignore_tls: number;
  keyword?: string | null;
  invert_keyword: number;
  json_path?: string | null;
  expected_value?: string | null;
  hostname?: string | null;
  port?: number | null;
  dns_resolve_type?: string | null;
  dns_resolve_server?: string | null;
  packet_size?: number | null;
  push_token?: string | null;
  extra_config?: string;
  created_at: string;
  updated_at: string;
  heartbeats: Heartbeat[];
  uptime_24h: number;
  uptime_30d: number;
  avg_ping: number | null;
  tags: MonitorTagView[];
  notification_ids: number[];
  tls_info?: TlsInfoView | null;
}

export interface NotificationItem {
  id: number;
  name: string;
  type: string;
  config: string;
  is_default: number;
  active: number;
  created_at: string;
}

export interface TagItem {
  id: number;
  name: string;
  color: string;
}

export interface MaintenanceItem {
  id: number;
  title: string;
  description: string;
  strategy: string;
  active: number;
}

export interface StatusPageConfig {
  id: number;
  slug: string;
  title: string;
  description: string;
  published: number;
  show_powered_by: number;
  footer_text?: string | null;
}

export interface IncidentItem {
  id: number;
  title: string;
  content: string;
  style: string;
  pin: number;
  active: number;
  created_at: string;
}
