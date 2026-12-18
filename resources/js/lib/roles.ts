import type { OrganizationStatus, Role } from '@/types';

export const roleLabels: Record<Role, string> = {
    super_admin: 'Super administrateur',
    owner: 'Propriétaire',
    manager: 'Gérant',
    cashier: 'Caissier',
    server: 'Serveur',
    bar: 'Bar',
    kitchen: 'Cuisine',
};

export const statusLabels: Record<OrganizationStatus, string> = {
    trial: 'Essai',
    active: 'Actif',
    grace_period: 'Période de grâce',
    read_only: 'Lecture seule',
    suspended: 'Suspendu',
};

export const statusTones = {
    trial: 'primary',
    active: 'success',
    grace_period: 'warning',
    read_only: 'danger',
    suspended: 'danger',
} as const satisfies Record<OrganizationStatus, string>;
