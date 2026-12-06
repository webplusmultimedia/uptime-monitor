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
