export type Role = 'super_admin' | 'owner' | 'manager' | 'cashier' | 'server' | 'bar' | 'kitchen';

export type OrganizationStatus = 'trial' | 'active' | 'grace_period' | 'read_only' | 'suspended';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: Role;
}

export interface EstablishmentSummary {
    id: number;
    name: string;
    city: string | null;
}

export interface Tenant {
    organization: {
        id: number;
        name: string;
        status: OrganizationStatus;
        grace_days_left: number | null;
    };
    establishments: EstablishmentSummary[];
    current_establishment_id: number | null;
}

export interface SharedProps {
    name: string;
    status: string | null;
    auth: { user: AuthUser | null };
    tenant: Tenant | null;
    [key: string]: unknown;
}
