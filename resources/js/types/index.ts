export interface User {
    id: number;
    name: string;
    email: string;
}

export interface SharedProps {
    [key: string]: unknown;
    name: string;
    status?: string | null;
    auth: { user: User | null };
}

export type MonitorStatus = 'pending' | 'up' | 'down' | 'paused';

export interface Monitor {
    id: number;
    user_id: number;
    name: string;
    url: string;
    interval_minutes: number;
    expected_status: number | null;
    is_active: boolean;
    status: MonitorStatus;
    consecutive_failures: number;
    last_response_time_ms: number | null;
    last_checked_at: string | null;
    next_check_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface CheckPoint {
    checked_at: string;
    response_time_ms: number | null;
    is_up: boolean;
}

export interface IncidentRow {
    id: number;
    started_at: string;
    resolved_at: string | null;
    duration_seconds: number | null;
    cause: string;
}

export interface Uptime {
    day: number | null;
    week: number | null;
    month: number | null;
}

export interface AvailabilityBar {
    start: string;
    checks: number;
    up: number;
}

export interface Availability {
    bars: AvailabilityBar[];
    incidents: number;
    down_seconds: number;
}
